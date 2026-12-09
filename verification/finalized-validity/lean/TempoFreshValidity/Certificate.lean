import CommonwareSimplex.Quorum
import TempoFreshValidity.Witness

/-! # Fresh certificate corollary

Connects Commonware certificate attribution with a specific Tempo application observation.
Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result
open commonware_verification_simplex
open commonware_verification_simplex.formal.environment.model

namespace TempoFreshValidity

/-- The pinned selector uses the certificate subject even if replay restored
a different local notarize. -/
private theorem certificate_candidate (id : U64) (certified : Bool) (replayed : Option U64) :
    ∃ state, (do
      let fresh ← signing.Signing.new Unit Unit
      replay.finalize_from_certificate fresh id certified replayed) =
      ok (if certified then some id else none, state) := by
  cases certified <;> cases replayed <;>
    (try (rename_i localSubject; by_cases he : id = localSubject)) <;>
    simp_all [replay.finalize_from_certificate, slot_core.Slot.new,
      slot_core.Slot.update_certificate, slot_core.Slot.replay_notarize,
      slot_core.Slot.try_record_verified, slot_core.Slot.finalize_candidate,
      slot_core.Slot.has_unequivocated_proposal, core.option.Option.is_some,
      core.option.OptionShared0T.copied, signing.Signing.new, signing.Signing.replay_notarize,
      signing.Signing.reserve_finalize, signing.Decision.is_pending]

/-- The executable search checks this equivalent form of the Commonware
matching-vote decision. -/
theorem honest_matching_admission (m : quorum.Member) (subject : U64) (n q : U32)
    (honest : m.faulty = false) :
    quorum.supports m (.MatchingNotarization subject n q) = ok (true, true) ↔
    m.left = true ∧ m.certified = true ∧ m.observed = some subject ∧
      quorum.admitted_before m subject n q = ok true := by
  cases o : m.observed with
  | none =>
    cases hl : m.left <;> simp [quorum.supports, honest, hl, o]
  | some observed =>
    obtain ⟨prior, ep⟩ := CommonwareSimplex.CertificateProof.prior_total m observed n q
    obtain ⟨_, chosen⟩ := certificate_candidate observed m.certified m.replayed_notarize
    simp [signing.Signing.new] at chosen
    cases hl : m.left <;> cases hc : m.certified <;> cases prior <;>
      by_cases hs : observed = subject <;>
      simp_all [quorum.supports, signing.Signing.new]

/-- An honest finalize share is issued only after the member's separately
attributed prior notarization and the finalization subject agree. -/
private theorem prior_witness (m : quorum.Member) (id : U64) (n q : U32)
    (honest : m.faulty = false)
    (vote : quorum.supports m (.MatchingNotarization id n q) = ok (true,true)) :
    quorum.has_witness m (.MatchingNotarization id n q) = ok true := by
  obtain ⟨_, _, observed, admitted⟩ := (honest_matching_admission m id n q honest).mp vote
  simpa [quorum.has_witness, observed, quorum.admitted_before] using admitted

end TempoFreshValidity

open tempo_verification_fresh_validity.formal
open tempo_verification_fresh_validity.formal.environment.model.evidence

namespace TempoFreshValidity

private theorem honest_evidence (mode : Mode) (e : Evidence)
    (valid : (do let v ← witness_vote mode; honest_vote mode v e) = ok true) :
    ∃ c, (e = .Built c ∨ e = .Verified c) ∧ c.parent_matches = true ∧
      c.context_matches = true ∧ c.header_passed = true ∧
      c.execution_passed = true ∧ c.boundary_passed = true := by
  have checked := claims.proofs.fresh_witness_has_passed_all_checks_true ⟨mode, e⟩
  cases mode <;> cases e <;>
    simp [claims.fresh_witness_has_passed_all_checks, witness_vote, honest_vote] at checked valid ⊢
  all_goals simp_all
  all_goals repeat' split at checked <;> simp_all

/-- The callback contract is attached to the particular honest issuer and
certified proposal. Inline uses an honest share of its prior notarization.
Deferred and coded use the successful certification of the finalize signer. -/
theorem certified_application_witness
    (ms : Slice quorum.Member) (subject : U64) (n f q : U32)
    (num : 0 < n.val) (size : ms.length = n.val)
    (faults : threshold.max_faults_3f1 n = ok f)
    (quorumSize : threshold.quorum_size n f = ok q)
    (finalizers byzantine : Finset Usize) (finalQuorum : q.val ≤ finalizers.card)
    (budget : byzantine.card ≤ f.val)
    (shares : ∀ j ∈ finalizers, ∃ m, ms.index_usize j = ok m ∧
      (m.faulty = true ↔ j ∈ byzantine) ∧
      quorum.supports m (.MatchingNotarization subject n q) = ok (true,true))
    (mode : Mode) (finalized : Subject) (receipt : Usize → Receipt)
    {T : Type} (B : Bind T) (binding : T)
    (certificate : B.commitment binding finalized.block = ok subject)
    (notarizers : quorum.Member → Finset Usize)
    (attribution : ∀ m, quorum.has_witness m (.MatchingNotarization subject n q) = ok true →
      q.val ≤ (notarizers m).card)
    (prior : ∀ m i, i ∈ notarizers m → ∃ r,
      m.notarize_receipts.val[i.val]? = some (some r) ∧ r.subject = subject ∧
      r.issued_at < m.notarization_at)
    (application : ∀ j i m, ms.index_usize j = ok m → m.faulty = false →
      quorum.supports m (.MatchingNotarization subject n q) = ok (true,true) →
      quorum.has_witness m (.MatchingNotarization subject n q) = ok true →
      (match mode with
       | .Inline => i ∉ byzantine ∧ ∃ r, m.notarize_receipts.val[i.val]? = some (some r) ∧
                     r.subject = subject ∧ r.issued_at < m.notarization_at
       | _ => i = j) →
      B.commitment binding (receipt i).subject.block = ok subject ∧
      (receipt i).subject.parent = finalized.parent ∧
      (receipt i).subject.context = finalized.context ∧
      (do let v ← witness_vote mode; honest_vote mode v (receipt i).evidence) = ok true) :
    ∃ j, ((receipt j).subject.block ≠ finalized.block ∧
        B.commitment binding (receipt j).subject.block = B.commitment binding finalized.block) ∨
      ((receipt j).subject = finalized ∧ ∃ c,
        ((receipt j).evidence = .Built c ∨ (receipt j).evidence = .Verified c) ∧
        c.parent_matches = true ∧ c.context_matches = true ∧ c.header_passed = true ∧
        c.execution_passed = true ∧ c.boundary_passed = true) := by
  obtain ⟨f', q', ef, eq, vf, vq⟩ := CommonwareSimplex.CertificateProof.threshold_spec n num
  have feq : f = f' := Result.ok_injective (faults.symm.trans ef)
  subst f'
  have qeq : q = q' := Result.ok_injective (quorumSize.symm.trans eq)
  subst q'
  have quorumHonest : byzantine.card < q.val := by omega
  have separate : ¬ finalizers ⊆ byzantine :=
    fun incl => (by have := Finset.card_le_card incl; omega)
  obtain ⟨j, hj, hjHonest⟩ := Finset.not_subset.mp separate
  obtain ⟨m, hm, fault, hs⟩ := shares j hj
  have hf : m.faulty = false := by cases he : m.faulty <;> simp_all
  have hw := prior_witness m subject n q hf hs
  obtain ⟨i, eligible⟩ : ∃ i : Usize, (match mode with
      | .Inline => i ∉ byzantine ∧ ∃ r, m.notarize_receipts.val[i.val]? = some (some r) ∧
                    r.subject = subject ∧ r.issued_at < m.notarization_at
      | _ => i = j) := by
    cases mode with
    | Inline =>
      have enough := attribution m hw
      have different : ¬ notarizers m ⊆ byzantine :=
        fun incl => (Nat.not_le_of_gt (by omega : byzantine.card < (notarizers m).card)) (Finset.card_le_card incl)
      obtain ⟨i, hin, hout⟩ := Finset.not_subset.mp different
      exact ⟨i, hout, prior m i hin⟩
    | Deferred => exact ⟨j, rfl⟩
    | Coded => exact ⟨j, rfl⟩
  obtain ⟨digest, parent, context, valid⟩ := application j i m hm hf hs hw (by cases mode <;> exact eligible)
  refine ⟨i, ?_⟩
  by_cases equal : (receipt i).subject.block = finalized.block
  · right
    have subjectEq : (receipt i).subject = finalized := by
      generalize e : (receipt i).subject = s at equal parent context ⊢
      cases s; cases finalized; congr
    exact ⟨subjectEq, honest_evidence mode _ valid⟩
  · exact Or.inl ⟨equal, digest.trans certificate.symm⟩

end TempoFreshValidity

import CommonwareSimplex.Quorum
import TempoFreshValidity.Witness

/-! # Fresh certificate corollary

Connects Commonware certificate attribution with a specific Tempo application observation.
Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result
open commonware_verification_simplex
open commonware_verification_simplex.formal.environment.model

open tempo_verification_fresh_validity
open tempo_verification_fresh_validity.formal
open tempo_verification_fresh_validity.formal.environment.model.evidence

namespace TempoFreshValidity

private theorem honest_evidence (mode : Mode) (e : Evidence)
    (valid : (do let v ← witness_vote mode; honest_vote mode v e) = ok true) :
    ∃ c, (e = .Built c ∨ e = .Verified c) ∧ c.parent_matches = true ∧
      c.context_matches = true ∧ c.header_passed = true ∧
      c.execution_passed = true ∧ c.boundary_passed = true := by
  cases mode <;> cases e <;> simp [witness_vote, honest_vote] at valid ⊢
  all_goals
    rename_i c
    obtain ⟨p, x, h, e, d⟩ := c
    cases p <;> cases x <;> cases h <;> cases e <;> cases d <;>
      simp [verified, validity.fresh_binding_matches, validity.CheckedHeader.new,
        validity.CheckedHeaderOption.executed, validity.CheckedExecution.finish] at valid ⊢

/-- A checked callback of the selected honest issuer either establishes the
exact finalized subject or opens a collision under the same commitment. -/
theorem checked_receipt (mode : Mode) (finalized : validity.CallbackSubject U64 U64)
    (receipt : Receipt) {T : Type} (B : Bind T) (binding : T)
    (matched : B.commitment binding receipt.subject.block = B.commitment binding finalized.block)
    (parent : receipt.subject.parent = finalized.parent)
    (context : receipt.subject.context = finalized.context)
    (valid : (do let v ← witness_vote mode; honest_vote mode v receipt.evidence) = ok true) :
    (receipt.subject.block ≠ finalized.block ∧
      B.commitment binding receipt.subject.block = B.commitment binding finalized.block) ∨
    (receipt.subject = finalized ∧ ∃ c,
      (receipt.evidence = .Built c ∨ receipt.evidence = .Verified c) ∧
      c.parent_matches = true ∧ c.context_matches = true ∧ c.header_passed = true ∧
      c.execution_passed = true ∧ c.boundary_passed = true) := by
  by_cases same : receipt.subject.block = finalized.block
  · right
    have subjectEq : receipt.subject = finalized := by
      generalize e : receipt.subject = s at same parent context ⊢
      cases s
      cases finalized
      congr
    exact ⟨subjectEq, honest_evidence mode _ valid⟩
  · exact Or.inl ⟨same, matched⟩

/-- Consume the authenticated witness and use the receipt of exactly its issuer. -/
theorem attributed_application_witness
    (n : U32) (members : Slice quorum.Member) (finalizers : Slice Bool)
    (subject : U64) (w : quorum.MatchingWitness)
    (run : quorum.matching_witness n members finalizers subject = ok (some w))
    (mode : Mode) (finalized : validity.CallbackSubject U64 U64) (receipt : Usize → Receipt)
    {T : Type} (B : Bind T) (binding : T)
    (certificate : B.commitment binding finalized.block = ok subject)
    (application : ∀ signer, signer.val < members.length →
      signer = (match mode with
       | .Inline => w.notarizer
       | _ => w.finalizer) →
      B.commitment binding (receipt signer).subject.block = ok subject ∧
      (receipt signer).subject.parent = finalized.parent ∧
      (receipt signer).subject.context = finalized.context ∧
      (do let v ← witness_vote mode; honest_vote mode v (receipt signer).evidence) = ok true) :
    ∃ signer, signer = (match mode with
      | .Inline => w.notarizer
      | _ => w.finalizer) ∧
      (((receipt signer).subject.block ≠ finalized.block ∧
         B.commitment binding (receipt signer).subject.block = B.commitment binding finalized.block) ∨
       ((receipt signer).subject = finalized ∧ ∃ c,
         ((receipt signer).evidence = .Built c ∨ (receipt signer).evidence = .Verified c) ∧
         c.parent_matches = true ∧ c.context_matches = true ∧ c.header_passed = true ∧
         c.execution_passed = true ∧ c.boundary_passed = true)) := by
  obtain ⟨_, _, _, fin, not, _⟩ :=
    CommonwareSimplex.CertificateProof.matching_witness_sound n members finalizers subject w run
  let signer := match mode with
    | .Inline => w.notarizer
    | _ => w.finalizer
  have bound : signer.val < members.length := by
    cases mode <;> assumption
  obtain ⟨digest, parent, context, valid⟩ := application signer bound rfl
  refine ⟨signer, ?_, checked_receipt mode finalized (receipt signer) B binding
    (digest.trans certificate.symm) parent context valid⟩
  cases mode <;> rfl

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
      quorum.matching_finalize m subject n q = ok true)
    (mode : Mode) (finalized : validity.CallbackSubject U64 U64) (receipt : Usize → Receipt)
    {T : Type} (B : Bind T) (binding : T)
    (certificate : B.commitment binding finalized.block = ok subject)
    (notarizers : quorum.Member → Finset Usize)
    (attribution : ∀ m, quorum.matching_observation m subject n q = ok true →
      q.val ≤ (notarizers m).card)
    (prior : ∀ m i, i ∈ notarizers m → ∃ r,
      m.notarize_receipts.val[i.val]? = some (some r) ∧ r.subject = subject ∧
      r.issued_at < m.notarization_at)
    (application : ∀ j i m, ms.index_usize j = ok m → m.faulty = false →
      quorum.matching_finalize m subject n q = ok true →
      quorum.matching_observation m subject n q = ok true →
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
  obtain ⟨_, _, emitted, seen, matching⟩ :=
    CommonwareSimplex.CertificateProof.matching_sound m subject n q
  have issuedTrue := Result.ok_injective (emitted.symm.trans hs)
  have hw : quorum.matching_observation m subject n q = ok true := by
    rw [seen, matching issuedTrue hf]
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
  exact ⟨i, checked_receipt mode finalized (receipt i) B binding
    (digest.trans certificate.symm) parent context valid⟩

end TempoFreshValidity

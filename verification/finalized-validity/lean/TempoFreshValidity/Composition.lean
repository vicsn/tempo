import TempoFreshValidity.Certificate

/-! # Fresh quorum composition

Proves the vote and receipt scans in the executable certified application claim.
Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result
open tempo_verification_fresh_validity.formal
open tempo_verification_fresh_validity.formal.environment.model.evidence
open commonware_verification_simplex

namespace tempo_verification_fresh_validity.formal.environment.model.quorum

private def Reviewed (r : RustM (Option Bool)) : Prop :=
  r = ok none ∨ r = ok (some true)

private def Healthy (review : Review) : Prop :=
  review.witness = false → review.shares.val ≤ review.faults.val

private theorem output {r : Result α} {P : α → Prop} (h : WP.spec r P) :
    ∃ x, r = ok x ∧ P x := by
  cases r <;> simp_all

private theorem increment_index (i : Usize) (bound : i.val < Usize.max) :
    ∃ j, i + 1#usize = ok j ∧ j.val = i.val + 1 :=
  output (Usize.add_spec (x := i) (y := 1#usize) (by scalar_tac))

private theorem healthy_new : ∃ state, Review.new = ok state ∧ Healthy state :=
  ⟨_, rfl, by simp [Healthy]⟩

private theorem saturating_val (x y : U32) :
    (core.num.U32.saturating_add x y).val = min U32.max (x.val + y.val) := by
  simp only [core.num.U32.saturating_add, UScalar.saturating_add, UScalar.val, BitVec.toNat_ofNat,
    UScalar.max_UScalarTy_U32_eq]
  rw [Nat.mod_eq_of_lt]
  exact lt_of_le_of_lt (Nat.min_le_left U32.max (x.val + y.val))
    (by simp [U32.max_eq, UScalarTy.numBits])

private theorem healthy_record (state : Review) (faulty share witness : Bool)
    (inv : Healthy state) (checked : share = true → faulty = false → witness = true) :
    ∃ s, Review.record state faulty share witness = ok s ∧ Healthy s := by
  unfold Review.record
  cases hw : state.witness <;> cases faulty <;> cases share <;> cases witness <;>
    simp_all [Healthy, saturating_val, lift]
  all_goals omega

private theorem healthy_admitted (state : Review) (f q : U32)
    (inv : Healthy state) (separate : f.val < q.val) :
    Reviewed (Review.admitted state f q) := by
  unfold Review.admitted
  split_ifs <;> simp_all [Reviewed, Healthy]
  cases h : state.witness <;> simp_all
  omega

private theorem vote_total (mode : Mode) (evidence : Evidence) :
    ∃ v, (do let w ← witness_vote mode; honest_vote mode w evidence) = ok v := by
  cases mode <;> cases evidence <;> simp [witness_vote, honest_vote]
  all_goals
    rename_i c
    rcases c with ⟨p, x, h, e, d⟩
    cases p <;> cases x <;> cases h <;> cases e <;> cases d <;>
      simp [checks_passed, validity.fresh_binding_matches,
        validity.CheckedHeader.new, validity.CheckedHeader.executed]

private theorem review_receipt_spec {T : Type _} (B : Bind T) (t : Round)
    (observations : Slice (Option Receipt))
    (binding : T) (i : Usize) (hi : i.val < observations.length)
    (total : ∀ input block, ∃ v, B.commitment input block = ok v) :
    Reviewed (review_receipt B t observations binding i) := by
  obtain ⟨entry, read, _⟩ := output (Slice.index_usize_spec observations i hi)
  unfold review_receipt
  cases entry with
  | none => simp [Reviewed, read]
  | some receipt =>
    obtain ⟨vote, hv⟩ := vote_total t.mode receipt.evidence
    obtain ⟨id, hid⟩ := total binding receipt.subject.block
    have checked := claims.proofs.finalized_subject_is_valid_true B binding ⟨t.mode, t.finalized, receipt⟩ total
    have hv' : ∃ w, witness_vote t.mode = ok w ∧ honest_vote t.mode w receipt.evidence = ok vote := by
      cases m : t.mode <;> simp_all [witness_vote]
    obtain ⟨w, hw, he⟩ := hv'
    cases vote <;> simp [read, hw, he, hid, checked, Reviewed]
    split_ifs <;> simp_all

private theorem prior_share_total (receipt : Option commonware_verification_simplex.formal.environment.model.quorum.NotarizeReceipt)
    (subject admitted : U64) : ∃ b, prior_share receipt subject admitted = ok b := by
  cases receipt with
  | none => exact ⟨_, rfl⟩
  | some r =>
    by_cases hs : r.subject = subject <;> by_cases ht : r.issued_at < admitted <;>
      simp [prior_share, hs, ht]

private theorem review_prior_loop_spec {T : Type _} (B : Bind T) (t : Round)
    (members : Slice commonware_verification_simplex.formal.environment.model.quorum.Member) (observations : Slice (Option Receipt))
    (binding : T) (member : commonware_verification_simplex.formal.environment.model.quorum.Member) (f q : U32)
    (state : Review) (i : Usize)
    (receipts : observations.length = members.length)
    (prior : member.notarize_receipts.length = members.length)
    (separate : f.val < q.val) (inv : Healthy state)
    (total : ∀ input block, ∃ v, B.commitment input block = ok v) :
    Reviewed (review_prior_loop B t members observations binding member f q state i) := by
  rw [review_prior_loop]
  split
  next h =>
    have hi : i.val < members.length := h
    obtain ⟨v, hv, _⟩ := output (Slice.index_usize_spec members i hi)
    obtain ⟨r, hr, _⟩ := output (alloc.vec.Vec.index_usize_spec member.notarize_receipts i (by omega))
    have hr' : alloc.vec.Vec.index (core.slice.index.SliceIndexUsizeSlice _) member.notarize_receipts i = ok r := hr
    obtain ⟨share, hs⟩ := prior_share_total r t.subject member.notarization_at
    have bound : members.length ≤ Usize.max := Slice.length_ineq members
    obtain ⟨j, hj, vj⟩ := increment_index i (by omega)
    cases share with
    | false =>
      obtain ⟨next, en, hn⟩ := healthy_record state v.faulty false false inv (by simp)
      simpa [hv, hr', hs, en, hj] using
        review_prior_loop_spec B t members observations binding member f q next j receipts prior separate hn total
    | true =>
      cases hf : v.faulty with
      | true =>
        obtain ⟨next, en, hn⟩ := healthy_record state true true false inv (by simp)
        simpa [hv, hf, hr', hs, en, hj] using
          review_prior_loop_spec B t members observations binding member f q next j receipts prior separate hn total
      | false =>
        rcases review_receipt_spec B t observations binding i (by omega) total with e | e
        · simp [hv, hf, hr', hs, e, Reviewed]
        · obtain ⟨next, en, hn⟩ := healthy_record state false true true inv (by simp)
          simpa [hv, hf, hr', hs, e, en, hj] using
            review_prior_loop_spec B t members observations binding member f q next j receipts prior separate hn total
  next =>
    exact healthy_admitted state f q inv separate
termination_by members.length - i.val
decreasing_by all_goals omega

private theorem review_prior_spec {T : Type _} (B : Bind T) (t : Round)
    (members : Slice commonware_verification_simplex.formal.environment.model.quorum.Member) (observations : Slice (Option Receipt))
    (binding : T) (member : commonware_verification_simplex.formal.environment.model.quorum.Member) (f q : U32)
    (receipts : observations.length = members.length)
    (prior : member.notarize_receipts.length = members.length)
    (separate : f.val < q.val)
    (total : ∀ input block, ∃ v, B.commitment input block = ok v) :
    Reviewed (review_prior B t members observations binding member f q) := by
  obtain ⟨state, hs, inv⟩ := healthy_new
  simpa [review_prior, hs] using
    review_prior_loop_spec B t members observations binding member f q state 0#usize receipts prior separate inv total

private theorem review_member_spec {T : Type _} (B : Bind T) (t : Round)
    (members : Slice commonware_verification_simplex.formal.environment.model.quorum.Member) (observations : Slice (Option Receipt))
    (binding : T) (member : commonware_verification_simplex.formal.environment.model.quorum.Member) (i : Usize) (n f q : U32)
    (hi : i.val < members.length) (receipts : observations.length = members.length)
    (separate : f.val < q.val)
    (total : ∀ input block, ∃ v, B.commitment input block = ok v) :
    Reviewed (review_member B t members observations binding member i n f q) := by
  cases hc : member.certified
  · simp [review_member, hc, Reviewed]
  cases hobs : member.observed with
  | none => simp [review_member, hc, hobs, Reviewed]
  | some id =>
    by_cases same : id = t.subject
    · by_cases he : member.notarize_receipts.len = members.len
      · have prior : member.notarize_receipts.length = members.length := congrArg (·.val) he
        have update : { member with observed := some t.subject, certified := true } = member := by
          cases member
          simp_all
        obtain ⟨b, hb⟩ := CommonwareSimplex.CertificateProof.prior_total member t.subject n q
        have inline := review_prior_spec B t members observations binding member f q receipts prior separate total
        have remote := review_receipt_spec B t observations binding i (by omega) total
        cases b <;> cases hm : t.mode <;>
          simp [review_member, hc, hobs, same, he, update, hb, hm, Reviewed] at inline remote ⊢ <;>
          first | exact inline | exact remote
      · simp [review_member, hc, hobs, same, he, Reviewed]
    · simp [review_member, hc, hobs, same, Reviewed]

private theorem review_finalize_share_spec {T : Type _} (B : Bind T) (t : Round)
    (members : Slice commonware_verification_simplex.formal.environment.model.quorum.Member) (observations : Slice (Option Receipt))
    (binding : T) (member : commonware_verification_simplex.formal.environment.model.quorum.Member) (i : Usize) (share : Bool) (n f q : U32)
    (hi : i.val < members.length) (receipts : observations.length = members.length)
    (separate : f.val < q.val)
    (total : ∀ input block, ∃ v, B.commitment input block = ok v) :
    ∃ result, review_finalize_share B t members observations binding member i share n f q = ok result ∧
      ∀ witness, result = some witness → share = true → member.faulty = false → witness = true := by
  cases share <;> cases hl : member.left <;> cases hf : member.faulty <;>
    simp [review_finalize_share, hl, hf]
  have good := review_member_spec B t members observations binding member i n f q hi receipts separate total
  rcases good with h | h <;> simp [h]

private theorem review_finalization_loop_spec {T : Type _} (B : Bind T) (t : Round)
    (members : Slice commonware_verification_simplex.formal.environment.model.quorum.Member) (votes : Slice Bool)
    (observations : Slice (Option Receipt))
    (binding : T) (n f q : U32)
    (state : Review) (i : Usize)
    (receipts : observations.length = members.length)
    (finalizers : votes.length = members.length)
    (separate : f.val < q.val) (inv : Healthy state)
    (total : ∀ input block, ∃ v, B.commitment input block = ok v) :
    Reviewed (review_finalization_loop B t.mode t.subject t.finalized.block t.finalized.parent t.finalized.context
      members votes observations binding n f q state i) := by
  rw [review_finalization_loop]
  split
  next h =>
    have hi : i.val < members.length := h
    obtain ⟨m, em, _⟩ := output (Slice.index_usize_spec members i hi)
    obtain ⟨share, es, _⟩ := output (Slice.index_usize_spec votes i (by omega))
    obtain ⟨o, eo, good⟩ := review_finalize_share_spec B t members observations binding m i share n f q hi receipts separate total
    have bound : members.length ≤ Usize.max := Slice.length_ineq members
    obtain ⟨j, hj, vj⟩ := increment_index i (by omega)
    simp [em, es, eo]
    cases o with
    | none => simp [Reviewed]
    | some witness =>
      obtain ⟨next, en, hn⟩ := healthy_record state m.faulty share witness inv (good witness rfl)
      simpa [en, hj] using
        review_finalization_loop_spec B t members votes observations binding n f q next j receipts finalizers separate hn total
  next =>
    exact healthy_admitted state f q inv separate
termination_by members.length - i.val
decreasing_by omega

theorem review_finalization_spec {T : Type _} (B : Bind T) (t : Round)
    (members : Slice commonware_verification_simplex.formal.environment.model.quorum.Member) (votes : Slice Bool)
    (observations : Slice (Option Receipt))
    (binding : T) (n : U32)
    (total : ∀ input block, ∃ v, B.commitment input block = ok v) :
    Reviewed (review_finalization B t members votes observations binding n) := by
  unfold review_finalization
  by_cases nz : n = 0#u32
  · simp [nz, Reviewed]
  have pos : 0 < n.val := by
    by_contra! eq
    apply nz
    apply UScalar.eq_of_val_eq
    scalar_tac
  have hn : (UScalar.cast .Usize n).val = n.val := by scalar_tac
  obtain ⟨id, eid⟩ := total binding t.finalized.block
  obtain ⟨f, q, ef, eq, vf, vq⟩ :=
    CommonwareSimplex.CertificateProof.threshold_spec n pos
  obtain ⟨state, hs, inv⟩ := healthy_new
  by_cases hm : members.val.length = n.val <;>
    by_cases hv : votes.val.length = n.val <;>
    by_cases hr : observations.val.length = n.val <;>
    by_cases hd : id.val = t.subject.val <;>
    simp [nz, lift, eid, hm, hv, hr, hd, ef, eq, hs, hn, Reviewed]
  have memberSize : members.length = n.val := hm
  have voteSize : votes.length = n.val := hv
  have receiptSize : observations.length = n.val := hr
  exact review_finalization_loop_spec B t members votes observations binding n f q state 0#usize
    (by omega) (by omega) (by omega) inv total

end tempo_verification_fresh_validity.formal.environment.model.quorum

namespace tempo_verification_fresh_validity.formal.claims.proofs

theorem certified_application_witness_true : claim% certified_application_witness := by
  intro T B binding input total
  have h := environment.model.quorum.review_finalization_spec B input.round
    (alloc.vec.Vec.deref input.members) (alloc.vec.Vec.deref input.finalizers)
    (alloc.vec.Vec.deref input.receipts) binding input.n total
  rcases h with h | h <;> simp [certified_application_witness, h]

end tempo_verification_fresh_validity.formal.claims.proofs

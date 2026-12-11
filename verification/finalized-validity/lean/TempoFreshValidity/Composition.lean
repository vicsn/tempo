import CommonwareSimplex.Quorum
import TempoFreshValidity.Witness

/-! # Fresh quorum composition

Selects the application receipt at the honest issuer identified by Commonware.
Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result
open tempo_verification_fresh_validity.formal
open tempo_verification_fresh_validity.formal.environment.model.evidence
open commonware_verification_simplex.formal.environment.model.quorum

namespace tempo_verification_fresh_validity.formal.environment.model.quorum

private def Reviewed (r : RustM (Option Bool)) : Prop :=
  r = ok none ∨ r = ok (some true)

private theorem vote_total (mode : Mode) (evidence : Evidence) :
    ∃ v, (do let w ← witness_vote mode; honest_vote mode w evidence) = ok v := by
  cases mode <;> cases evidence <;> simp [witness_vote, honest_vote]
  all_goals
    rename_i c
    rcases c with ⟨p, x, h, e, d⟩
    cases p <;> cases x <;> cases h <;> cases e <;> cases d <;>
      simp [verified, validity.fresh_binding_matches,
        validity.CheckedHeader.new, validity.CheckedHeaderOption.executed, validity.CheckedExecution.finish]

private theorem output {r : Result α} {P : α → Prop} (h : WP.spec r P) :
    ∃ x, r = ok x ∧ P x := by
  cases r <;> simp_all

private theorem review_receipt_spec {T : Type _} (B : Bind T) (t : Round)
    (observations : Slice (Option Receipt)) (binding : T) (i : Usize)
    (total : ∀ input block, ∃ v, B.commitment input block = ok v) :
    Reviewed (review_receipt B t observations binding i) := by
  by_cases hi : i.val < observations.length
  · have inBounds : ¬ observations.len ≤ i := by scalar_tac
    obtain ⟨entry, read, _⟩ := output (Slice.index_usize_spec observations i hi)
    cases entry with
    | none => simp [review_receipt, inBounds, read, Reviewed]
    | some receipt =>
      obtain ⟨vote, hv⟩ := vote_total t.mode receipt.evidence
      obtain ⟨id, hid⟩ := total binding receipt.subject.block
      have checked := claims.proofs.finalized_subject_is_valid_true B binding ⟨t.mode, t.finalized, receipt⟩ total
      have hv' : ∃ w, witness_vote t.mode = ok w ∧ honest_vote t.mode w receipt.evidence = ok vote := by
        cases m : t.mode <;> simp_all [witness_vote]
      obtain ⟨w, hw, he⟩ := hv'
      cases vote <;> simp [review_receipt, inBounds, read, hw, he, hid, checked, Reviewed]
      split_ifs <;> simp_all
  · have outOfBounds : observations.len ≤ i := by scalar_tac
    simp [review_receipt, outOfBounds, Reviewed]

theorem review_finalization_spec {T : Type _} (B : Bind T) (t : Round)
    (members : Slice Member) (votes : Slice Bool) (observations : Slice (Option Receipt))
    (binding : T) (n : U32)
    (total : ∀ input block, ∃ v, B.commitment input block = ok v) :
    Reviewed (review_finalization B t members votes observations binding n) := by
  obtain ⟨id, eid⟩ := total binding t.finalized.block
  obtain ⟨result, run⟩ := CommonwareSimplex.CertificateProof.matching_witness_total n members votes t.subject
  by_cases sizes : observations.len = members.len <;> by_cases eq : id.val = t.subject.val <;>
    cases result <;>
    simp [review_finalization, eid, run, sizes, eq, Reviewed]
  obtain ⟨mode, subject, finalized⟩ := t
  cases mode <;>
    simpa [Reviewed] using review_receipt_spec B ⟨_, subject, finalized⟩ observations binding _ total

end tempo_verification_fresh_validity.formal.environment.model.quorum

namespace tempo_verification_fresh_validity.formal.claims.proofs

theorem certified_application_witness_true : claim% certified_application_witness := by
  intro T B binding input total
  have h := environment.model.quorum.review_finalization_spec B input.round
    input.members.deref input.finalizers.deref input.receipts.deref binding input.n total
  rcases h with h | h <;> simp [certified_application_witness, h]

end tempo_verification_fresh_validity.formal.claims.proofs

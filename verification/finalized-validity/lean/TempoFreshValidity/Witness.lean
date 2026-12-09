import TempoFreshValidity.Gen.Funs
import CommonwareVerification.Check

/-! # Fresh witnesses and subject binding

Proves the selected witness clears each check and binds the finalized subject or yields a collision.
Checked; nothing here is trusted.
-/

open Aeneas.Std
open tempo_verification_fresh_validity
open tempo_verification_fresh_validity.formal.environment.model.evidence

namespace tempo_verification_fresh_validity.formal.claims.proofs

theorem fresh_witness_has_passed_all_checks_true :
    claim% fresh_witness_has_passed_all_checks := by
  intro input
  obtain ⟨mode, evidence⟩ := input
  cases mode <;> cases evidence <;>
    simp [fresh_witness_has_passed_all_checks, honest_vote, witness_vote,
      checks_passed, validity.fresh_binding_matches, validity.CheckedHeader.new, validity.CheckedHeader.executed]
  all_goals
    rename_i c
    rcases c with ⟨p, c, h, e, d⟩
    cases p <;> cases c <;> cases h <;> cases e <;> cases d <;> simp

theorem finalized_subject_is_valid_true : claim% finalized_subject_is_valid := by
  intro T B bind input total
  obtain ⟨mode, f, receipt⟩ := input
  obtain ⟨s, ev⟩ := receipt
  obtain ⟨hb, ob⟩ := total bind s.block
  obtain ⟨hf, ofi⟩ := total bind f.block
  cases mode <;> cases ev <;>
    simp [finalized_subject_is_valid, honest_vote, witness_vote, checks_passed,
      validity.fresh_binding_matches, validity.CheckedHeader.new, validity.CheckedHeader.executed, ob, ofi]
  all_goals
    rename_i c
    obtain ⟨p, x, h, e, d⟩ := c
    cases p <;> cases x <;> cases h <;> cases e <;> cases d <;> simp <;>
      (intro _ _ eq _; exact UScalar.eq_of_val_eq eq)

end tempo_verification_fresh_validity.formal.claims.proofs

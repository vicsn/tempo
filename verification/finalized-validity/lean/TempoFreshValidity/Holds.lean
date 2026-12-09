import TempoFreshValidity.Gen.Funs
import CommonwareVerification.Check

open Aeneas.Std
open tempo_verification_fresh_validity
open tempo_verification_fresh_validity.formal.model

namespace tempo_verification_fresh_validity.formal.claims

theorem fresh_witness_has_passed_all_checks.holds :
    claim% fresh_witness_has_passed_all_checks := by
  intro mode evidence
  cases mode <;> cases evidence <;>
    simp [fresh_witness_has_passed_all_checks, honest_vote, witness_vote,
      checks_passed, validity.fresh_binding_matches, validity.CheckedHeader.new, validity.CheckedHeader.executed]
  all_goals
    rename_i c
    rcases c with ⟨p, c, h, e, d⟩
    cases p <;> cases c <;> cases h <;> cases e <;> cases d <;> simp

theorem finalized_subject_is_valid.holds : claim% finalized_subject_is_valid := by
  intro T B bind mode f receipt total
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

#check_claims tempo_verification_fresh_validity.formal.claims

end tempo_verification_fresh_validity.formal.claims

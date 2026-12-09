import TempoFreshValidity.Composition

/-! # Claim theorems

Exports the checked statement for each extracted Rust claim.
Checked; nothing here is trusted.
-/

namespace tempo_verification_fresh_validity.formal.claims

theorem callback_preserves_checked_subject.holds : claim% callback_preserves_checked_subject :=
  proofs.callback_preserves_checked_subject_true

theorem fresh_witness_has_passed_all_checks.holds : claim% fresh_witness_has_passed_all_checks :=
  proofs.fresh_witness_has_passed_all_checks_true

theorem finalized_subject_is_valid.holds : claim% finalized_subject_is_valid :=
  proofs.finalized_subject_is_valid_true

theorem certified_application_witness.holds : claim% certified_application_witness :=
  proofs.certified_application_witness_true

end tempo_verification_fresh_validity.formal.claims

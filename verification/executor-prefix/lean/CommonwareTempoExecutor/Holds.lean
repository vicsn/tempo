import CommonwareTempoExecutor.Agreement

/-! # Claim theorems

Exports the checked statement for each extracted Rust claim.
Checked; nothing here is trusted.
-/

namespace tempo_verification_executor.formal.claims

theorem acknowledgement_is_covered.holds : claim% acknowledgement_is_covered :=
  proofs.acknowledgement_is_covered_true

theorem redelivery_requires_canonical_hash.holds : claim% redelivery_requires_canonical_hash :=
  proofs.redelivery_requires_canonical_hash_true

theorem acknowledged_prefix_agreement.holds : claim% acknowledged_prefix_agreement :=
  proofs.acknowledged_prefix_agreement_true

theorem authenticated_acknowledgements_agree.holds : claim% authenticated_acknowledgements_agree :=
  proofs.authenticated_acknowledgements_agree_true

end tempo_verification_executor.formal.claims

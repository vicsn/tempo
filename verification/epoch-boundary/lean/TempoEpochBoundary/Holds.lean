import TempoEpochBoundary.Admission

/-! # Claim theorems

Connects the proofs in `TempoEpochBoundary.Admission` to the Rust claim checker.

Checked; nothing here is trusted.
-/

namespace tempo_verification_epoch_boundary.formal.claims

theorem boundary_admission.holds : claim% boundary_admission := proofs.boundary_admission_true

end tempo_verification_epoch_boundary.formal.claims

import TempoFollower.Scope

/-! # Claim theorems

Connects the proofs in `TempoFollower.Scope` to the Rust claim checker.

Checked; nothing here is trusted.
-/

namespace tempo_verification_follower.formal.claims

theorem binds_finality.holds : claim% binds_finality := proofs.binds_finality_true

theorem binds_boundary.holds : claim% binds_boundary := proofs.binds_boundary_true

theorem retires_fallbacks.holds : claim% retires_fallbacks := proofs.retires_fallbacks_true

theorem finality_after_boundary.holds : claim% finality_after_boundary := proofs.finality_after_boundary_true

end tempo_verification_follower.formal.claims

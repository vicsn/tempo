import CommonwareTempoRecovery.Identity

/-! # Claim theorems

Connects the proofs in `CommonwareTempoRecovery.Identity` to the Rust claim checker.

Checked; nothing here is trusted.
-/

namespace tempo_verification_recovery.formal.claims

theorem delivered_execution_agrees.holds : claim% delivered_execution_agrees := proofs.delivered_execution_agrees_true

theorem checked_wire_agrees.holds : claim% checked_wire_agrees := proofs.checked_wire_agrees_true

theorem decoded_wire_is_retained.holds : claim% decoded_wire_is_retained := proofs.decoded_wire_is_retained_true

end tempo_verification_recovery.formal.claims

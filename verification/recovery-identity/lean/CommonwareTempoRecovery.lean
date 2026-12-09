import CommonwareTempoRecovery.Holds

/-! # CommonwareTempoRecovery

Checks that every executable Rust claim has a matching theorem.

Checked; nothing here is trusted.
-/

/--
info: checked the claims [checked_wire_agrees,
 decoded_wire_is_retained,
 delivered_execution_agrees]
of tempo_verification_recovery.formal.claims
-/
#guard_msgs (whitespace := lax) in
#check_claims tempo_verification_recovery.formal.claims

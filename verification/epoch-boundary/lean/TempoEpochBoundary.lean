import TempoEpochBoundary.Holds

/-! # TempoEpochBoundary

Checks that every executable Rust claim has a matching theorem.

Checked; nothing here is trusted.
-/

/--
info: checked the claims [boundary_admission]
of tempo_verification_epoch_boundary.formal.claims
-/
#guard_msgs (whitespace := lax) in
#check_claims tempo_verification_epoch_boundary.formal.claims

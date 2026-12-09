import TempoFollower.Holds

/-! # TempoFollower

Checks that every executable Rust claim has a matching theorem.

Checked; nothing here is trusted.
-/

/--
info: checked the claims [binds_boundary,
 binds_finality,
 finality_after_boundary,
 retires_fallbacks]
of tempo_verification_follower.formal.claims
-/
#guard_msgs (whitespace := lax) in
#check_claims tempo_verification_follower.formal.claims

import TempoNotarization.Holds

/-! # TempoNotarization

Checks that every executable Rust claim has a matching theorem.

Checked; nothing here is trusted.
-/

/--
info: checked the claims [assigned_shard_matches_vote,
 authenticated_roster_has_shards,
 counted_quorum_has_shards,
 fresh_notarization_has_assigned_shard_evidence]
of tempo_verification_notarization.formal.claims
-/
#guard_msgs (whitespace := lax) in
#check_claims tempo_verification_notarization.formal.claims

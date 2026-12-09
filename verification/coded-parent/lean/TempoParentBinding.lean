import TempoParentBinding.Holds

/-! # TempoParentBinding

Checks that every executable Rust claim has a matching theorem.

Checked; nothing here is trusted.
-/

/--
info: checked the claims [accepted_parent_is_selected,
 decoded_parent_digest_matches,
 fresh_finality_binds_parent,
 quorums_include_honest_votes,
 reproposal_routing]
of tempo_parent_binding.formal.claims
-/
#guard_msgs (whitespace := lax) in
#check_claims tempo_parent_binding.formal.claims

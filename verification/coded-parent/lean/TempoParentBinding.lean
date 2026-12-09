import TempoParentBinding.Holds

/--
info: checked the claims [accepted_parent_is_selected,
 decoded_parent_digest_matches,
 fresh_finality_binds_parent,
 quorums_include_honest_votes]
of tempo_parent_binding.claims
-/
#guard_msgs in
#check_claims tempo_parent_binding.claims

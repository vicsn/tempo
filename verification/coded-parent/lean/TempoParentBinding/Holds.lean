import TempoParentBinding.Binding

/-! # Claim theorems

Connects the proofs in `TempoParentBinding.Binding` to the Rust claim checker.

Checked; nothing here is trusted.
-/

namespace tempo_parent_binding.formal.claims

theorem decoded_parent_digest_matches.holds : claim% decoded_parent_digest_matches := proofs.decoded_parent_digest_matches_true

theorem accepted_parent_is_selected.holds : claim% accepted_parent_is_selected := proofs.accepted_parent_is_selected_true

theorem fresh_finality_binds_parent.holds : claim% fresh_finality_binds_parent := proofs.fresh_finality_binds_parent_true

theorem quorums_include_honest_votes.holds : claim% quorums_include_honest_votes := proofs.quorums_include_honest_votes_true

theorem reproposal_routing.holds : claim% reproposal_routing := proofs.reproposal_routing_true

end tempo_parent_binding.formal.claims

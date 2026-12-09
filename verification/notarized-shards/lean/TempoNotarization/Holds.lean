import TempoNotarization.AssignedIndices

/-! # Claim theorems

Connects the proofs in `TempoNotarization.AssignedIndices` to the Rust claim checker.

Checked; nothing here is trusted.
-/

namespace tempo_verification_notarization.formal.claims

theorem fresh_notarization_has_assigned_shard_evidence.holds : claim% fresh_notarization_has_assigned_shard_evidence := proofs.fresh_notarization_has_assigned_shard_evidence_true

theorem assigned_shard_matches_vote.holds : claim% assigned_shard_matches_vote := proofs.assigned_shard_matches_vote_true

theorem authenticated_roster_has_shards.holds : claim% authenticated_roster_has_shards := proofs.authenticated_roster_has_shards_true

theorem counted_quorum_has_shards.holds : claim% counted_quorum_has_shards :=
  proofs.counted_quorum_has_shards_true

end tempo_verification_notarization.formal.claims

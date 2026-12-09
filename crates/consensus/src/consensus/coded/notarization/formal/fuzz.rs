//! Drive the same claim entry points on arbitrary owned inputs.

use super::claims::{self, inputs};

#[derive(arbitrary::Arbitrary)]
pub enum Claim {
    FreshNotarizationHasAssignedShardEvidence(inputs::FreshNotarizationHasAssignedShardEvidence),
    AssignedShardMatchesVote(inputs::AssignedShardMatchesVote),
    CountedQuorumHasShards(inputs::CountedQuorumHasShards),
    AuthenticatedRosterHasShards(inputs::AuthenticatedRosterHasShards),
}

impl Claim {
    /// Assert the selected claim against the verification environment.
    pub fn check(&self) {
        assert!(match self {
            Self::FreshNotarizationHasAssignedShardEvidence(input) =>
                claims::fresh_notarization_has_assigned_shard_evidence(input),
            Self::AssignedShardMatchesVote(input) => claims::assigned_shard_matches_vote(input),
            Self::CountedQuorumHasShards(input) => claims::counted_quorum_has_shards(input),
            Self::AuthenticatedRosterHasShards(input) =>
                claims::authenticated_roster_has_shards(input),
        });
    }
}

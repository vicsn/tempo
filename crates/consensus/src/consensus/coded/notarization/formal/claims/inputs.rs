//! Owned inputs quantified over by the claims.

use super::super::environment::model;

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct FreshNotarizationHasAssignedShardEvidence {
    pub(crate) counts: model::Counts,
    pub(crate) signers: usize,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct AssignedShardMatchesVote {
    pub(crate) member: model::Member,
    pub(crate) index: usize,
    pub(crate) proposer: usize,
    pub(crate) commitment: u64,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct CountedQuorumHasShards {
    pub(crate) c: model::Counts,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct AuthenticatedRosterHasShards {
    pub(crate) members: Vec<model::Member>,
    pub(crate) proposer: usize,
    pub(crate) commitment: u64,
}

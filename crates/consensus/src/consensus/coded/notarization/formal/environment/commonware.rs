//! Projection of the release's assigned shard classifier and readiness decision.

#[path = "commonware/decisions.rs"]
mod decisions;

pub(crate) use decisions::{
    fresh_verification, is_assigned_shard, is_assigned_shard_ready, mark_dispersed, max_faults,
    minimum_shards, quorum, verify_assigned_shard,
};

struct CommonState {
    assigned_shard_verified: bool,
}

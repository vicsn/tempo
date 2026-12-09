//! Executable acknowledgement properties.

use commonware_verification_simplex::formal::ancestry::history::Round;

use super::{
    model::{Chain, History, Observation, admission},
    transport::{Transcript, paired_delivery},
};

/// **Acknowledgements have a durable endpoint.** (Safety.) A released height is within
/// the pending range, tracked finality, and the matching persisted prefix. A stale
/// persisted fork or a read above the requested bound cannot release a waiter.
pub fn acknowledgement_is_covered(observation: &Observation, height: u64) -> bool {
    !observation.releases(height)
        || (observation.lowest_pending <= height
            && height <= observation.persisted_height
            && observation.persisted_height <= observation.highest_pending
            && observation.persisted_height <= observation.tracked_finalized
            && observation.persisted_digest == observation.pending_digest)
}

/// **Redelivery checks execution identity.** (Safety.) At or below the tracked
/// finality floor, successful admission implies a match with the canonical execution
/// hash. This prevents restart catchup from queuing a conflicting old block.
pub fn redelivery_requires_canonical_hash(
    delivered: u64,
    tracked_finalized: u64,
    canonical_matches: bool,
) -> bool {
    !admission(delivered, tracked_finalized, canonical_matches)
        || tracked_finalized < delivered
        || canonical_matches
}

/// **Matched delivery acknowledgements agree.** (Safety.) Given the same
/// delivered payload and height, two durable acknowledgements expose the
/// same execution hash.
pub fn acknowledged_prefix_agreement<T: Chain>(
    chain: &T,
    left: &History,
    right: &History,
    height: u64,
) -> bool {
    !left.release.releases(height)
        || !right.release.releases(height)
        || !left.consistent(chain, height)
        || !right.consistent(chain, height)
        || left.finalized_payload != right.finalized_payload
        || left.disk_hash == right.disk_hash
}

/// **Authenticated acknowledgements agree.** (Safety.) Independent durable
/// releases at the same height agree when their delivered payloads come from
/// the paired row of two quorum-finalized Commonware histories. Each release
/// can use a different persistence endpoint and finality floor.
pub fn authenticated_acknowledgements_agree<T: Chain>(
    chain: &T,
    left: &History,
    right: &History,
    height: u64,
    transcript: &Transcript,
    rows: &[Round],
) -> bool {
    let Some((left_payload, right_payload)) = paired_delivery(transcript, rows) else {
        return true;
    };
    left.finalized_payload != left_payload
        || right.finalized_payload != right_payload
        || !left.release.releases(height)
        || !right.release.releases(height)
        || !left.consistent(chain, height)
        || !right.consistent(chain, height)
        || left.disk_hash == right.disk_hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redelivery_requires_a_canonical_match() {
        assert!(!admission(2, 3, false));
        assert!(!admission(3, 3, false));
        assert!(admission(3, 3, true));
        assert!(admission(4, 3, false));
    }

    #[test]
    fn rejects_uncovered_persistence_and_releases_a_matching_prefix() {
        let mut observation = Observation {
            lowest_pending: 2,
            highest_pending: 5,
            tracked_finalized: 4,
            persisted_height: 5,
            persisted_digest: 42,
            pending_digest: 42,
        };
        assert!(!observation.releases(2));
        observation.persisted_height = 3;
        observation.persisted_digest = 43;
        assert!(!observation.releases(2));
        observation.persisted_digest = 42;
        for height in 0..=6 {
            assert!(acknowledgement_is_covered(&observation, height));
            assert_eq!(observation.releases(height), (2..=3).contains(&height));
        }
    }
}

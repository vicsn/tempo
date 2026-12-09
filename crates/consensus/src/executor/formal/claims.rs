//! Executable acknowledgement properties.

use super::environment::{
    model::delivery::paired_delivery,
    model::{Chain, admission},
};

#[path = "claims/inputs.rs"]
pub mod inputs;

/// **Acknowledgements have a durable endpoint.** (Safety.) A height released for `input`
/// is within the pending range, tracked finality and matching persisted prefix. A stale
/// persisted fork or a read above the requested bound cannot release a waiter.
pub fn acknowledgement_is_covered(input: &inputs::AcknowledgementIsCovered) -> bool {
    let observation = &input.observation;
    let height = input.height;
    !observation.releases(height)
        || (observation.lowest_pending <= height
            && height <= observation.persisted_height
            && observation.persisted_height <= observation.highest_pending
            && observation.persisted_height <= observation.tracked_finalized
            && observation.persisted_digest == observation.pending_digest)
}

/// **Redelivery checks execution identity.** (Safety.) If `input` describes admission at or
/// below the tracked finality floor, the delivered hash matches the canonical execution
/// hash. This prevents restart catchup from queuing a conflicting old block.
pub fn redelivery_requires_canonical_hash(input: &inputs::RedeliveryRequiresCanonicalHash) -> bool {
    let inputs::RedeliveryRequiresCanonicalHash {
        delivered,
        tracked_finalized,
        canonical_matches,
    } = *input;
    !admission(delivered, tracked_finalized, canonical_matches)
        || tracked_finalized < delivered
        || canonical_matches
}

/// **Matched delivery acknowledgements agree.** (Safety.) When both histories in
/// `input` release its height, are consistent under `chain` and have the same
/// delivered payload, the releases expose the same execution hash. The endpoints
/// can differ, as can the two observations of persistence.
pub fn acknowledged_prefix_agreement<T: Chain>(
    chain: &T,
    input: &inputs::AcknowledgedPrefixAgreement,
) -> bool {
    let inputs::AcknowledgedPrefixAgreement {
        left,
        right,
        height,
    } = input;
    let height = *height;
    !left.release.releases(height)
        || !right.release.releases(height)
        || !left.consistent(chain, height)
        || !right.consistent(chain, height)
        || left.finalized_payload != right.finalized_payload
        || left.disk_hash == right.disk_hash
}

/// **Authenticated acknowledgements agree.** (Safety.) If the paired row of the
/// two sealed Commonware histories in `input` supplies both delivered payloads,
/// two releases at its height that are consistent under `chain` agree. Each
/// release can use a different persistence endpoint and finality floor.
pub fn authenticated_acknowledgements_agree<T: Chain>(
    chain: &T,
    input: &inputs::AuthenticatedAcknowledgementsAgree,
) -> bool {
    let inputs::AuthenticatedAcknowledgementsAgree {
        left,
        right,
        height,
        transcript,
        rows,
    } = input;
    let height = *height;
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

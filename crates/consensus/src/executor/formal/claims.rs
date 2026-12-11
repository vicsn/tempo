//! Executable acknowledgement properties.

use super::environment::model::{Chain, admission, delivery::paired_delivery};

#[path = "claims/inputs.rs"]
pub mod inputs;

/// **Acknowledgements have a durable endpoint.** (Safety.) A height released for `input`
/// is within the pending range, tracked finality and matching persisted prefix. A stale
/// persisted fork or a read above the requested bound cannot release a waiter.
/// Depends 55% on trusted code (statement 20%, assumptions 35%, plumbing 0%) of 64 lines.
pub fn acknowledgement_is_covered(input: &inputs::AcknowledgementIsCovered) -> bool {
    let observation = &input.observation;
    let height = input.height;
    !observation.releases(height)
        || (observation.lowest_pending <= height
            && height <= observation.persisted_height
            && observation.persisted_height <= observation.highest_pending
            && observation.persisted_height <= observation.tracked_finalized
            && match observation.pending_digest {
                Some(pending) => observation.persisted_digest == pending,
                None => false,
            })
}

/// **Redelivery checks execution identity.** (Safety.) If `input` describes admission at or
/// below the tracked finality floor, the delivered hash matches the canonical execution
/// hash. This prevents restart catchup from queuing a conflicting old block.
/// Depends 82% on trusted code (statement 59%, assumptions 23%, plumbing 0%) of 17 lines.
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
/// Depends 62% on trusted code (statement 22%, assumptions 40%, plumbing 0%) of 76 lines.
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

/// **Authenticated acknowledgements agree.** (Safety.) If the paired row of
/// the sealed Commonware histories supplies both delivered payloads, the first
/// release at the queried height in each response sequence agrees when both
/// releases are consistent under `chain`. Replicas can observe different
/// stale responses, persistence endpoints and finality floors.
/// Depends 81% on trusted code (statement 18%, assumptions 63%, plumbing 0%) of 154 lines.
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
    if left.finalized_payload != left_payload || right.finalized_payload != right_payload {
        return true;
    }
    let Some(left) = left.select_release(height) else {
        return true;
    };
    let Some(right) = right.select_release(height) else {
        return true;
    };
    !left.consistent(chain, height)
        || !right.consistent(chain, height)
        || left.disk_hash == right.disk_hash
}

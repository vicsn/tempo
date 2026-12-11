//! Executable acknowledgement properties.

use super::environment::model::{Chain, delivery::admitted, output};
use crate::acknowledgement::admits_redelivery;

#[path = "claims/inputs.rs"]
pub mod inputs;

/// **Acknowledgements have a durable endpoint.** (Safety.) A height released for `input`
/// is within the pending range, tracked finality and matching persisted prefix. A stale
/// persisted fork or a read above the requested bound cannot release a waiter.
/// Depends 57% on trusted code (statement 15%, assumptions 42%, plumbing 0%) of 93 lines.
pub fn acknowledgement_is_covered(input: &inputs::AcknowledgementIsCovered) -> bool {
    let observation = &input.observation;
    let height = input.height;
    !observation.releases(height)
        || (observation.query_pending
            && observation.lowest_pending <= height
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
/// Depends 44% on trusted code (statement 44%, assumptions 0%, plumbing 0%) of 25 lines.
pub fn redelivery_requires_canonical_hash(input: &inputs::RedeliveryRequiresCanonicalHash) -> bool {
    let inputs::RedeliveryRequiresCanonicalHash {
        delivered,
        tracked_finalized,
        delivered_digest,
        canonical,
    } = *input;
    !admits_redelivery(delivered, tracked_finalized, delivered_digest, canonical)
        || tracked_finalized < delivered
        || matches!(canonical, Some(digest) if digest == delivered_digest)
}

/// **Matched delivery acknowledgements agree.** (Safety.) When both histories in
/// `input` release its height, are consistent under `chain` and have the same
/// delivered payload, the releases expose the same execution hash. The endpoints
/// can differ, as can the two observations of persistence.
/// Depends 61% on trusted code (statement 16%, assumptions 45%, plumbing 0%) of 104 lines.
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

/// **Authenticated acknowledgement logs are prefix comparable.** (Safety.) After a
/// shared floor, independently observed honest execution acknowledgement logs may
/// end at different positions. Given authenticated consensus output prefixes at their
/// own observation times, each recorded hash needs its own first successful release
/// by that observation and ancestry evidence for the corresponding consensus block.
/// The shorter log equals the prefix of the longer log, including empty logs.
/// This pairwise result covers block identities in one ordinary rotating epoch.
/// Showing that one actor's outputs grow over time requires a separate temporal
/// invariant. Upstream obligations
/// include cryptographic attribution, causal receipt and release timestamps, the
/// mapping from the shared consensus floor to the execution floor, the projection
/// of live Marshal and executor events (including across epochs and recovery),
/// and execution hash and ancestry binding. Actor scheduling and transaction
/// decoding and linearization within blocks remain outside the claim.
/// Depends 79% on trusted code (statement 12%, assumptions 67%, plumbing 0%) of 189 lines.
pub fn authenticated_acknowledgements_agree<T: Chain>(
    chain: &T,
    input: &inputs::AuthenticatedAcknowledgementsAgree,
) -> bool {
    !admitted(
        &input.transcript,
        &input.rows,
        &input.left_consensus,
        &input.right_consensus,
    ) || !output::bound_log(
        chain,
        input.execution_floor,
        input.left_consensus.at,
        &input.left,
        &input.left_consensus.entries,
    ) || !output::bound_log(
        chain,
        input.execution_floor,
        input.right_consensus.at,
        &input.right,
        &input.right_consensus.entries,
    ) || output::prefix_comparable(&input.left, &input.right)
}

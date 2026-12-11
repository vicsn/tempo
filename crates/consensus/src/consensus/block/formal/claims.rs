#[path = "claims/inputs.rs"]
pub(crate) mod inputs;

#[path = "claims/terms.rs"]
mod terms;

use terms::{execution_collision, wire_collision};

use super::{
    super::recovery::retain_wire,
    environment::{
        commonware::{ExpectedCommitment, expected_commitment},
        model::{Identity, accepts_whole},
    },
};

/// **Delivered execution identity.** (Safety.) Two accepted whole blocks under the same
/// commitment agree on the execution block unless they exhibit a collision in execution identity.
/// This also applies when either response reused a certified root.
/// Depends 100% on trusted code (statement 25%, assumptions 12%, plumbing 63%) of 85 lines.
pub(crate) fn delivered_execution_agrees<T: Identity>(
    identity: &T,
    input: &inputs::DeliveredExecutionAgrees,
) -> bool {
    let inputs::DeliveredExecutionAgrees {
        ref a,
        ref b,
        commitment,
        a_annotation,
        b_annotation,
    } = *input;
    if !accepts_whole(identity, a, expected_commitment(a_annotation, commitment))
        || !accepts_whole(identity, b, expected_commitment(b_annotation, commitment))
    {
        return true;
    }
    a.execution == b.execution || execution_collision(identity, a.execution, b.execution)
}

/// **Checked wire identity.** (Safety.) Given two independently checked whole-block responses
/// to one commitment, different payloads exhibit a collision in the coding root under the
/// commitment's configuration.
/// Depends 100% on trusted code (statement 28%, assumptions 15%, plumbing 57%) of 65 lines.
pub(crate) fn checked_wire_agrees<T: Identity>(
    identity: &T,
    input: &inputs::CheckedWireAgrees,
) -> bool {
    let inputs::CheckedWireAgrees {
        ref a,
        ref b,
        commitment,
    } = *input;
    let expected = ExpectedCommitment::Untrusted(commitment);
    if !accepts_whole(identity, a, expected) || !accepts_whole(identity, b, expected) {
        return true;
    }
    a.wire == b.wire || wire_collision(identity, commitment.config, a.wire, b.wire)
}

/// **Decoded bytes preserve their provenance.** (Safety and liveness.) After an exact decode,
/// the bytes kept for re-encoding are the received bytes. An incomplete decode retains nothing.
/// The received bytes may differ from a local re-encoding of the decoded block.
/// Depends 70% on trusted code (statement 70%, assumptions 0%, plumbing 0%) of 10 lines.
pub(crate) fn decoded_wire_is_retained(input: &inputs::DecodedWireIsRetained) -> bool {
    let inputs::DecodedWireIsRetained { unread, received } = *input;
    match retain_wire(unread, received) {
        Some(kept) => unread == 0 && kept == received,
        None => unread != 0,
    }
}

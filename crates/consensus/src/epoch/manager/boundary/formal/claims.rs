//! Claims about the exact gate called before registering the validator scheme.

#[path = "claims/inputs.rs"]
pub(crate) mod inputs;

/// **Epoch admission checks the boundary evidence and preserves the floor.** (Safety and
/// liveness.) The gate admits exactly when both heights, the execution identity, the incoming
/// epoch and the committee agree, and any present certificate names the supplied outgoing
/// epoch. Admission preserves the supplied floor and timestamp. The installed scheme and its
/// floor depend on this decision.
/// Depends 55% on trusted code (statement 55%, assumptions 0%, plumbing 0%) of 49 lines.
pub(crate) fn boundary_admission(input: &inputs::BoundaryAdmission) -> bool {
    let inputs::BoundaryAdmission {
        ref evidence,
        height,
        outgoing_epoch,
        incoming_epoch,
        floor_and_timestamp,
    } = *input;
    let matching_epoch = match (evidence.certificate_epoch, outgoing_epoch) {
        (None, _) => true,
        (Some(actual), Some(expected)) => actual == expected,
        (Some(_), None) => false,
    };
    let expected = evidence.header_height == height
        && evidence.finalized_height == height
        && evidence.header_identity == evidence.finalized_identity
        && evidence.outcome_epoch == incoming_epoch
        && evidence.outcome_committee.0 == evidence.transition_committee.0
        && evidence.outcome_committee.1 == evidence.transition_committee.1
        && matching_epoch;
    match evidence.bind_floor(height, outgoing_epoch, incoming_epoch, floor_and_timestamp) {
        Some(accepted) => {
            expected && accepted.0 == floor_and_timestamp.0 && accepted.1 == floor_and_timestamp.1
        }
        None => !expected,
    }
}

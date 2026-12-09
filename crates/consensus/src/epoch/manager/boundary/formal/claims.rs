//! Claims about the exact gate called before registering the validator scheme.

use super::model::Evidence;

/// Admission is equivalent to agreement on height, payload and committee. When
/// supplied, a certificate must belong to the predecessor epoch. The accepted
/// floor is passed through intact, including information beyond the execution
/// identity in coded mode.
pub fn boundary_admission(
    evidence: &Evidence,
    height: u64,
    outgoing_epoch: Option<u64>,
    incoming_epoch: u64,
    floor_and_timestamp: (u64, u64),
) -> bool {
    let matching_epoch = match (evidence.certificate_epoch, outgoing_epoch) {
        (None, _) => true,
        (Some(actual), Some(expected)) => actual == expected,
        (Some(_), None) => false,
    };
    let expected = evidence.header_height == height
        && evidence.finalized_height == height
        && evidence.header_identity == evidence.finalized_identity
        && evidence.outcome_epoch == incoming_epoch
        && evidence.outcome_committee == evidence.transition_committee
        && matching_epoch;
    match evidence
        .observe()
        .bind_floor(height, outgoing_epoch, incoming_epoch, floor_and_timestamp)
    {
        Some(accepted) => {
            expected && accepted.0 == floor_and_timestamp.0 && accepted.1 == floor_and_timestamp.1
        }
        None => !expected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_boundary_inputs() {
        for header_height in 0..2 {
            for finalized_height in 0..2 {
                for header_identity in 0..2 {
                    for finalized_identity in 0..2 {
                        for outcome_epoch in 0..2 {
                            for certificate_epoch in [None, Some(0), Some(1)] {
                                for outcome_committee in 0..2 {
                                    for transition_committee in 0..2 {
                                        let evidence = Evidence {
                                            header_height,
                                            finalized_height,
                                            header_identity,
                                            finalized_identity,
                                            outcome_epoch,
                                            certificate_epoch,
                                            outcome_committee,
                                            transition_committee,
                                        };
                                        assert!(boundary_admission(
                                            &evidence,
                                            0,
                                            None,
                                            0,
                                            (71, 111)
                                        ));
                                        assert!(boundary_admission(
                                            &evidence,
                                            1,
                                            Some(0),
                                            1,
                                            (71, 111)
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

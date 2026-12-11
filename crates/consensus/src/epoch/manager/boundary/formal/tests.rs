use super::claims::{boundary_admission, inputs::BoundaryAdmission};
use crate::boundary::Boundary;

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
                                    let evidence = || Boundary {
                                        header_height,
                                        finalized_height,
                                        header_identity,
                                        finalized_identity,
                                        outcome_epoch,
                                        certificate_epoch,
                                        outcome_committee: (
                                            outcome_committee,
                                            transition_committee,
                                        ),
                                        transition_committee: (
                                            transition_committee,
                                            outcome_committee,
                                        ),
                                    };
                                    assert!(boundary_admission(&BoundaryAdmission {
                                        evidence: evidence(),
                                        height: 0,
                                        outgoing_epoch: None,
                                        incoming_epoch: 0,
                                        floor_and_timestamp: (71, 111)
                                    }));
                                    assert!(boundary_admission(&BoundaryAdmission {
                                        evidence: evidence(),
                                        height: 1,
                                        outgoing_epoch: Some(0),
                                        incoming_epoch: 1,
                                        floor_and_timestamp: (71, 111)
                                    }));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

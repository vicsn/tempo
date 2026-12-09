use super::{
    claims::{boundary_admission, inputs::BoundaryAdmission},
    environment::model::Evidence,
};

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
                                    assert!(boundary_admission(&BoundaryAdmission {
                                        evidence,
                                        height: 0,
                                        outgoing_epoch: None,
                                        incoming_epoch: 0,
                                        floor_and_timestamp: (71, 111)
                                    }));
                                    assert!(boundary_admission(&BoundaryAdmission {
                                        evidence,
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

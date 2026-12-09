use super::{
    claims::{self, inputs},
    environment::model::Boundary,
};

#[test]
fn epoch_key_takes_precedence_over_the_network_fallback() {
    assert!(claims::binds_finality(&inputs::BindsFinality {
        body_valid: true,
        digest_matches: true,
        block_epoch: Some(2),
        certificate_epoch: 2,
        registered_signature_valid: Some(false),
        fallback_from_epoch: 1,
        fallback_signature_valid: true,
    }));
    assert!(claims::finality_after_boundary(
        &inputs::FinalityAfterBoundary {
            boundary: Boundary {
                tip_valid: true,
                linked: true,
                height: 9,
                epoch_end: 9,
                next_epoch: 2,
                outcome_epoch: 2,
            },
            cert_epoch: 2,
            block_epoch: Some(2),
            body_valid: true,
            digest_matches: true,
            boundary_key_valid: false,
            fallback_key_valid: true,
        }
    ));
}

#[test]
fn verified_boundary_installs_its_successor_and_retires_its_fallback() {
    assert!(claims::binds_boundary(&inputs::BindsBoundary {
        accepted_tip: true,
        bound_to_tip: true,
        height: 9,
        epoch_end: 9,
        next_epoch: 2,
        claimed: 2,
    }));
    assert!(claims::retires_fallbacks(&inputs::RetiresFallbacks {
        fallback: true,
        scope: 2,
        rotation: 2,
    }));
}

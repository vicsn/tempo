use alloy_consensus::{BlockHeader as _, Header};
use commonware_consensus::types::{Epoch, FixedEpocher};
use commonware_macros::test_traced;
use commonware_runtime::{Runner as _, deterministic};
use reth_node_core::primitives::SealedBlock;
use tempo_chainspec::NetworkIdentity;
use tempo_primitives::{Block as TempoBlock, BlockBody, TempoHeader};

use super::{Error, FinalizationVerifier};
use crate::follow::test_utils::{
    EPOCH_LENGTH, dkg_fixture, make_block, make_certified_block, make_finalization,
};

#[test_traced]
fn tracks_boundary_identity() {
    deterministic::Runner::default().start(|mut context| async move {
        let current = dkg_fixture(&mut context, Epoch::zero());
        let next = dkg_fixture(&mut context, Epoch::new(1));
        let verifier = FinalizationVerifier::new(
            NetworkIdentity {
                from_epoch: 0,
                identity: *current.outcome.network_identity(),
            },
            FixedEpocher::new(EPOCH_LENGTH),
        );

        let block = make_block(EPOCH_LENGTH.get(), None);
        let speculative = make_finalization(&block, Epoch::new(1), &current.schemes);
        verifier
            .decode_and_verify(
                &mut context,
                &make_certified_block(block.clone(), &speculative),
            )
            .expect("an unregistered epoch uses the configured fallback");

        let boundary = make_block(EPOCH_LENGTH.get() - 1, Some(&next.outcome));
        let finalization = make_finalization(&boundary, Epoch::zero(), &current.schemes);
        let certified = make_certified_block(boundary.clone(), &finalization);
        verifier
            .decode_and_verify(&mut context, &certified)
            .expect("current identity should verify the boundary");

        verifier
            .decode_dkg_outcome_and_register_boundary(
                boundary.header().extra_data().as_ref(),
                Epoch::new(1),
            )
            .expect("boundary should install the next identity");

        assert!(matches!(
            verifier.decode_and_verify(
                &mut context,
                &make_certified_block(block.clone(), &speculative),
            ),
            Err(Error::CertificateVerification(
                super::CertificateVerificationError::Invalid
            ))
        ));
        let finalization = make_finalization(&block, Epoch::new(1), &next.schemes);
        let certified = make_certified_block(block, &finalization);
        verifier
            .decode_and_verify(&mut context, &certified)
            .expect("installed identity should verify the next epoch");
    });
}

#[test_traced]
fn rejects_epoch_mismatching_block_height() {
    deterministic::Runner::default().start(|mut context| async move {
        let fixture = dkg_fixture(&mut context, Epoch::zero());
        let verifier = FinalizationVerifier::new(
            NetworkIdentity {
                from_epoch: 0,
                identity: *fixture.outcome.network_identity(),
            },
            FixedEpocher::new(EPOCH_LENGTH),
        );

        let block = make_block(EPOCH_LENGTH.get(), None);
        let finalization = make_finalization(&block, Epoch::zero(), &fixture.schemes);
        let certified = make_certified_block(block, &finalization);
        assert!(matches!(
            verifier.decode_and_verify(&mut context, &certified),
            Err(Error::EpochMismatch {
                height,
                expected: 1,
                actual: 0,
            }) if height == EPOCH_LENGTH.get()
        ));
    });
}

#[test_traced]
fn rejects_block_body_that_does_not_match_header() {
    deterministic::Runner::default().start(|mut context| async move {
        let fixture = dkg_fixture(&mut context, Epoch::zero());
        let verifier = FinalizationVerifier::new(
            NetworkIdentity {
                from_epoch: 0,
                identity: *fixture.outcome.network_identity(),
            },
            FixedEpocher::new(EPOCH_LENGTH),
        );

        let block = make_block(1, None);
        let finalization = make_finalization(&block, Epoch::zero(), &fixture.schemes);
        let mut certified = make_certified_block(block, &finalization);
        let hash = certified.block.hash();
        certified.block = SealedBlock::new_unchecked(
            TempoBlock {
                header: TempoHeader {
                    inner: Header {
                        number: 1,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                body: BlockBody {
                    withdrawals: Some(Default::default()),
                    ..Default::default()
                },
            },
            hash,
        )
        .into();

        assert!(matches!(
            verifier.decode_and_verify(&mut context, &certified),
            Err(Error::BlockBodyMismatch(_))
        ));
    });
}

#[test_traced]
fn rejects_unrepresentable_height_before_verifying() {
    deterministic::Runner::default().start(|mut context| async move {
        let trusted = dkg_fixture(&mut context, Epoch::zero());
        let untrusted = dkg_fixture(&mut context, Epoch::new(7));
        let verifier = FinalizationVerifier::new(
            NetworkIdentity {
                from_epoch: 0,
                identity: *trusted.outcome.network_identity(),
            },
            FixedEpocher::new(EPOCH_LENGTH),
        );

        // A block in the final partial epoch, certified with keys the verifier does not trust.
        let block = make_block(u64::MAX, None);
        let finalization = make_finalization(&block, Epoch::new(7), &untrusted.schemes);
        let certified = make_certified_block(block, &finalization);
        assert!(matches!(
            verifier.decode_and_verify(&mut context, &certified),
            Err(Error::HeightOutOfRange { height }) if height == u64::MAX
        ));
    });
}

#[test_traced]
fn advanced_identity_retires_the_previous_fallback() {
    deterministic::Runner::default().start(|mut context| async move {
        let retired = dkg_fixture(&mut context, Epoch::zero());
        let rotated = dkg_fixture(&mut context, Epoch::new(1));
        let mut verifier = FinalizationVerifier::new(
            NetworkIdentity {
                from_epoch: 0,
                identity: *retired.outcome.network_identity(),
            },
            FixedEpocher::new(EPOCH_LENGTH),
        );

        let epoch = Epoch::new(2);
        let block = make_block(epoch.get() * EPOCH_LENGTH.get(), None);
        let old_certificate = make_finalization(&block, epoch, &retired.schemes);
        let old_certified = make_certified_block(block.clone(), &old_certificate);
        verifier
            .decode_and_verify(&mut context, &old_certified)
            .expect("the fallback is available before observing the rotation");

        assert!(verifier.advance_network_identity(NetworkIdentity {
            from_epoch: 1,
            identity: *rotated.outcome.network_identity(),
        }));
        // An older boundary must not reinstate the retired identity.
        assert!(!verifier.advance_network_identity(NetworkIdentity {
            from_epoch: 0,
            identity: *retired.outcome.network_identity(),
        }));
        // A later boundary that keeps the key (a reshare) must not move the fallback forward.
        assert!(!verifier.advance_network_identity(NetworkIdentity {
            from_epoch: 2,
            identity: *rotated.outcome.network_identity(),
        }));
        assert_eq!(verifier.network_identity().from_epoch, 1);

        // Retirement must also remove the older key cached while verifying epoch 2.
        assert!(matches!(
            verifier.decode_and_verify(&mut context, &old_certified),
            Err(Error::CertificateVerification(
                super::CertificateVerificationError::FallbackVerificationFailed
            ))
        ));

        let finalization = make_finalization(&block, Epoch::new(2), &rotated.schemes);
        verifier
            .decode_and_verify(&mut context, &make_certified_block(block, &finalization))
            .expect("the rotated identity should verify a later epoch");
    });
}

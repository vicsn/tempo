//! Exercises the production acknowledgement decisions and delivery composition.

use super::{
    claims::{
        self,
        inputs::{
            AcknowledgedPrefixAgreement, AcknowledgementIsCovered,
            AuthenticatedAcknowledgementsAgree, RedeliveryRequiresCanonicalHash,
        },
    },
    environment::model::{self, Observation, admission, delivery as transport},
};
use commonware_verification_simplex::formal::environment::model::history::{
    Attempt, Build, Header, Round, Shares, Voter,
};

fn build(parent: u64, captured_payload: u64, payload: u64, at: u64, finalized: bool) -> Build {
    Build {
        header: Header { parent, payload },
        captured_payload,
        local: true,
        at,
        notarized_at: at + 2,
        finalized,
    }
}

fn round(left: Option<Build>, right: Option<Build>, at: u64) -> Round {
    let notarize = |candidate: Build| Attempt {
        issued: at + 1,
        signed: Some(candidate.header),
        observed: None,
        received: 0,
    };
    let finalize = |candidate: Build| Attempt {
        issued: at + 4,
        signed: Some(candidate.header),
        observed: Some(candidate.header),
        received: at + 3,
    };
    Round {
        left,
        right,
        left_decided_at: at + 5,
        right_decided_at: at + 5,
        voters: vec![Voter {
            faulty: false,
            notarize: Shares {
                left: left.map(notarize),
                right: right.map(notarize),
            },
            decision: Shares {
                left: left.map(finalize),
                right: right.map(finalize),
            },
        }],
    }
}

#[test]
fn selected_delivery_is_common_to_differently_sealed_histories() {
    let left = build(0, 99, 7, 10, true);
    let right = build(0, 99, 7, 10, false);
    let right_tip = build(1, 7, 8, 20, true);
    let rows = [
        round(Some(left), Some(right), 10),
        round(None, Some(right_tip), 20),
    ];
    let mut transcript = transport::Transcript {
        committee: 1,
        floor: 0,
        payload: 99,
        delivery: 0,
    };
    assert_eq!(transport::paired_delivery(&transcript, &rows), Some((7, 7)));

    struct Chain;
    impl model::Chain for Chain {
        fn project(&self, payload: u64) -> u64 {
            payload
        }

        fn ancestor(&self, descendant: u64, height: u64) -> u64 {
            match (descendant, height) {
                (8, 1) => 7,
                _ => descendant,
            }
        }
    }
    let first = model::History {
        release: model::Observation {
            lowest_pending: 1,
            highest_pending: 1,
            tracked_finalized: 1,
            persisted_height: 1,
            persisted_digest: 7,
            pending_digest: Some(7),
        },
        disk_hash: 7,
        finalized_payload: 7,
    };
    let second = model::History {
        release: model::Observation {
            lowest_pending: 1,
            highest_pending: 2,
            tracked_finalized: 2,
            persisted_height: 2,
            persisted_digest: 8,
            pending_digest: Some(8),
        },
        disk_hash: 7,
        finalized_payload: 7,
    };
    // Each provider reports a stale endpoint before its matching response.
    // The replicas observe different heights and different stale digests.
    let first_responses = [
        Observation {
            persisted_digest: 41,
            ..first.release
        },
        Observation { ..first.release },
    ];
    let second_responses = [
        Observation {
            persisted_digest: 42,
            ..second.release
        },
        Observation { ..second.release },
    ];
    assert_eq!(
        first_responses.map(|response| response.releases(1)),
        [false, true]
    );
    assert_eq!(
        second_responses.map(|response| response.releases(1)),
        [false, true]
    );
    assert!(first.consistent(&Chain, 1));
    assert!(second.consistent(&Chain, 1));
    transcript.delivery = 1;
    assert_eq!(transport::paired_delivery(&transcript, &rows), None);

    transcript.delivery = 0;
    let input = AuthenticatedAcknowledgementsAgree {
        left: model::Responses {
            reads: first_responses.into(),
            disk_hash: first.disk_hash,
            finalized_payload: first.finalized_payload,
        },
        right: model::Responses {
            reads: second_responses.into(),
            disk_hash: second.disk_hash,
            finalized_payload: second.finalized_payload,
        },
        height: 1,
        transcript,
        rows: rows.into(),
    };
    assert!(claims::authenticated_acknowledgements_agree(&Chain, &input));

    let conflicting = [
        round(Some(left), Some(build(0, 99, 42, 10, false)), 10),
        round(None, Some(right_tip), 20),
    ];
    assert_eq!(
        transport::paired_delivery(&input.transcript, &conflicting),
        None
    );
    let local = AcknowledgedPrefixAgreement {
        left: input.left.select_release(1).expect("left release"),
        right: input.right.select_release(1).expect("right release"),
        height: input.height,
    };
    assert_eq!(local.left.release.persisted_height, 1);
    assert_eq!(local.right.release.persisted_height, 2);
    assert!(claims::acknowledged_prefix_agreement(&Chain, &local));
}

#[test]
fn redelivery_requires_a_canonical_match() {
    assert!(!admission(2, 3, false));
    assert!(!admission(3, 3, false));
    assert!(admission(3, 3, true));
    assert!(admission(4, 3, false));
    assert!(claims::redelivery_requires_canonical_hash(
        &RedeliveryRequiresCanonicalHash {
            delivered: 3,
            tracked_finalized: 3,
            canonical_matches: true,
        }
    ));
}

#[test]
fn rejects_uncovered_persistence_and_releases_a_matching_prefix() {
    let mut observation = Observation {
        lowest_pending: 2,
        highest_pending: 5,
        tracked_finalized: 4,
        persisted_height: 5,
        persisted_digest: 42,
        pending_digest: Some(42),
    };
    assert!(!observation.releases(2));
    observation.persisted_height = 3;
    observation.persisted_digest = 43;
    assert!(!observation.releases(2));
    observation.persisted_digest = 42;
    observation.pending_digest = None;
    assert!(!observation.releases(2));
    observation.pending_digest = Some(42);
    observation.persisted_height = 1;
    assert!(!observation.releases(2));
    observation.persisted_height = 3;
    for height in 0..=6 {
        let input = AcknowledgementIsCovered {
            observation: Observation { ..observation },
            height,
        };
        assert!(claims::acknowledgement_is_covered(&input));
        assert_eq!(observation.releases(height), (2..=3).contains(&height));
    }
}

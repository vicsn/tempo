use super::*;
use commonware_verification_simplex::formal::ancestry::history::{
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
            pending_digest: 7,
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
            pending_digest: 8,
        },
        disk_hash: 7,
        finalized_payload: 7,
    };
    assert!(first.release.releases(1) && first.consistent(&Chain, 1));
    assert!(second.release.releases(1) && second.consistent(&Chain, 1));
    assert!(claims::authenticated_acknowledgements_agree(
        &Chain,
        &first,
        &second,
        1,
        &transcript,
        &rows,
    ));

    transcript.delivery = 1;
    assert_eq!(transport::paired_delivery(&transcript, &rows), None);

    let conflicting = [
        round(Some(left), Some(build(0, 99, 42, 10, false)), 10),
        round(None, Some(right_tip), 20),
    ];
    transcript.delivery = 0;
    assert_eq!(transport::paired_delivery(&transcript, &conflicting), None);
}

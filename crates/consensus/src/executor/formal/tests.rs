//! Exercises the production acknowledgement decisions and delivery composition.

use std::collections::BTreeMap;

use super::{
    claims::{
        self,
        inputs::{
            AcknowledgedPrefixAgreement, AcknowledgementIsCovered,
            AuthenticatedAcknowledgementsAgree, RedeliveryRequiresCanonicalHash,
        },
    },
    environment::model::{self, Observation, delivery as transport, output},
};
use crate::acknowledgement::admits_redelivery;
use commonware_verification_simplex::formal::environment::model::history::{
    Attempt, Build, Header, Observation as ConsensusOutput, Output, Round, Shares, Voter,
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
fn independently_observed_acknowledgement_logs_share_a_prefix() {
    let left = build(0, 99, 7, 10, true);
    let right = build(0, 99, 7, 10, false);
    let right_tip = build(1, 7, 8, 30, true);
    let mut skipped = round(None, None, 20);
    skipped.voters[0].decision.right = Some(Attempt {
        issued: 24,
        signed: None,
        observed: None,
        received: 0,
    });
    let rows = vec![
        round(Some(left), Some(right), 10),
        skipped,
        round(None, Some(right_tip), 30),
    ];
    let transcript = transport::Transcript {
        committee: 1,
        floor: 0,
        payload: 99,
    };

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

    let block = |height, hash, endpoint, pending, stale, released_at| output::AcknowledgedBlock {
        height,
        released_at,
        responses: model::Responses {
            reads: vec![
                Observation {
                    lowest_pending: 1,
                    highest_pending: endpoint,
                    tracked_finalized: endpoint,
                    persisted_height: endpoint,
                    persisted_digest: stale,
                    pending_digest: Some(pending),
                    query_pending: true,
                },
                Observation {
                    lowest_pending: 1,
                    highest_pending: endpoint,
                    tracked_finalized: endpoint,
                    persisted_height: endpoint,
                    persisted_digest: pending,
                    pending_digest: Some(pending),
                    query_pending: true,
                },
            ],
            finalized_payload: hash,
            disk_hash: hash,
        },
    };
    let log_entry = |view, parent, payload| Output {
        view,
        parent,
        payload,
    };
    let mut input = AuthenticatedAcknowledgementsAgree {
        left: vec![block(1, 7, 1, 7, 41, 16)],
        right: vec![block(1, 7, 2, 8, 42, 36), block(2, 8, 2, 8, 42, 36)],
        execution_floor: 0,
        left_consensus: ConsensusOutput {
            at: 16,
            entries: vec![log_entry(1, 0, 7)],
        },
        right_consensus: ConsensusOutput {
            at: 36,
            entries: vec![log_entry(1, 0, 7), log_entry(3, 1, 8)],
        },
        transcript,
        rows,
    };

    let authenticated = |input: &AuthenticatedAcknowledgementsAgree| {
        transport::admitted(
            &input.transcript,
            &input.rows,
            &input.left_consensus,
            &input.right_consensus,
        )
    };
    let right_bound = |input: &AuthenticatedAcknowledgementsAgree| {
        output::bound_log(
            &Chain,
            input.execution_floor,
            input.right_consensus.at,
            &input.right,
            &input.right_consensus.entries,
        )
    };
    assert!(input.left.len() < input.right.len());
    assert!(authenticated(&input));
    assert!(output::bound_log(
        &Chain,
        input.execution_floor,
        input.left_consensus.at,
        &input.left,
        &input.left_consensus.entries,
    ));
    assert!(right_bound(&input));
    assert!(output::prefix_comparable(&input.left, &input.right));
    assert!(output::prefix_comparable(&input.right, &input.left));
    assert!(claims::authenticated_acknowledgements_agree(&Chain, &input));

    let local = AcknowledgedPrefixAgreement {
        left: input.left[0]
            .responses
            .select_release(1)
            .expect("left release"),
        right: input.right[0]
            .responses
            .select_release(1)
            .expect("right release"),
        height: 1,
    };
    assert_eq!(local.left.release.persisted_height, 1);
    assert_eq!(local.right.release.persisted_height, 2);
    assert!(claims::acknowledged_prefix_agreement(&Chain, &local));

    let full_left = [block(1, 7, 1, 7, 41, 16), block(2, 8, 2, 8, 41, 36)];
    assert!(output::prefix_comparable(&full_left, &input.right));
    input.right[1].responses.disk_hash = 42;
    assert!(!right_bound(&input));
    assert!(!output::prefix_comparable(&full_left, &input.right));
    assert!(output::prefix_comparable(&input.left, &input.right));
    input.right[1].responses.disk_hash = 8;

    input.right[0].responses.disk_hash = 42;
    assert!(!right_bound(&input));
    assert!(!output::prefix_comparable(&input.left, &input.right));
    input.right[0].responses.disk_hash = 7;
    input.right.swap(0, 1);
    assert!(!right_bound(&input));
    input.right.swap(0, 1);
    input.right[1].responses.reads[1].query_pending = false;
    assert!(!right_bound(&input));
    input.right[1].responses.reads[1].query_pending = true;
    input.right[1].released_at = 37;
    assert!(!right_bound(&input));
    input.right[1].released_at = 36;
    input.right_consensus.at = 34;
    assert!(!authenticated(&input));
    input.right_consensus.at = 36;
    input.right_consensus.entries[0].payload = 42;
    assert!(!authenticated(&input));
    input.right_consensus.entries[0].payload = 7;
    // Exchange the observers, including their authenticated receipt evidence.
    std::mem::swap(&mut input.left, &mut input.right);
    std::mem::swap(&mut input.left_consensus, &mut input.right_consensus);
    for row in &mut input.rows {
        std::mem::swap(&mut row.left, &mut row.right);
        std::mem::swap(&mut row.left_decided_at, &mut row.right_decided_at);
        for voter in &mut row.voters {
            std::mem::swap(&mut voter.notarize.left, &mut voter.notarize.right);
            std::mem::swap(&mut voter.decision.left, &mut voter.decision.right);
        }
    }
    assert!(input.left.len() > input.right.len());
    assert!(authenticated(&input));
    assert!(output::bound_log(
        &Chain,
        input.execution_floor,
        input.left_consensus.at,
        &input.left,
        &input.left_consensus.entries,
    ));
    assert!(right_bound(&input));
    assert!(claims::authenticated_acknowledgements_agree(&Chain, &input));

    input.left.clear();
    input.left_consensus.entries.clear();
    input.left_consensus.at = 0;
    assert!(authenticated(&input));
    assert!(claims::authenticated_acknowledgements_agree(&Chain, &input));
}

#[test]
fn redelivery_requires_a_canonical_match() {
    assert!(!admits_redelivery(2, 3, 11, None));
    assert!(!admits_redelivery(3, 3, 11, Some(12)));
    assert!(admits_redelivery(3, 3, 11, Some(11)));
    assert!(admits_redelivery(4, 3, 11, None));
    assert!(claims::redelivery_requires_canonical_hash(
        &RedeliveryRequiresCanonicalHash {
            delivered: 3,
            tracked_finalized: 3,
            delivered_digest: 11,
            canonical: Some(11),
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
        query_pending: true,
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
    observation.query_pending = false;
    assert!(!observation.releases(2));
    observation.query_pending = true;
    for height in 0..=6 {
        let input = AcknowledgementIsCovered {
            observation: Observation { ..observation },
            height,
        };
        assert!(claims::acknowledgement_is_covered(&input));
        assert_eq!(observation.releases(height), (2..=3).contains(&height));
    }
}

#[test]
fn at_maximum_height_every_pending_key_is_released() {
    let observation = Observation {
        lowest_pending: u64::MAX - 1,
        highest_pending: u64::MAX,
        tracked_finalized: u64::MAX,
        persisted_height: u64::MAX,
        persisted_digest: 11,
        pending_digest: Some(11),
        query_pending: true,
    };
    assert!(observation.releases(u64::MAX));
    assert!(observation.releases(u64::MAX - 1));
    assert!(!observation.releases(u64::MAX - 2));

    let pending = BTreeMap::from([(u64::MAX - 2, ()), (u64::MAX, ())]);
    let split = |mut pending: BTreeMap<u64, ()>, next| {
        let retained = pending.split_off(&next);
        (pending, retained)
    };
    let (released, retained) =
        crate::acknowledgement::drain_prefix(pending, u64::MAX - 1, split, BTreeMap::new());
    assert_eq!(released, BTreeMap::from([(u64::MAX - 2, ())]));
    assert_eq!(retained, BTreeMap::from([(u64::MAX, ())]));
    let (released, retained) =
        crate::acknowledgement::drain_prefix(retained, u64::MAX, split, BTreeMap::new());
    assert_eq!(released, BTreeMap::from([(u64::MAX, ())]));
    assert!(retained.is_empty());
}

//! Exercises fresh validity and representative certificate observations.

use super::{
    claims::{
        callback_preserves_checked_subject, certified_application_witness,
        finalized_subject_is_valid, fresh_witness_has_passed_all_checks,
        inputs::{
            CallbackPreservesCheckedSubject, CertifiedApplicationWitness, FinalizedSubjectIsValid,
            FreshWitnessHasPassedAllChecks,
        },
    },
    environment::model::{
        quorum::{Round, review_finalization},
        *,
    },
};
use crate::validity::CallbackSubject;

use commonware_verification_simplex::formal::environment::model::quorum::{
    Member, NotarizeReceipt,
};

struct Binding;

impl Bind for Binding {
    fn commitment(&self, block: u64) -> u64 {
        block % 10
    }
}

fn member(i: usize) -> Member {
    Member {
        faulty: i == 0,
        left: i < 3,
        right: false,
        right_first: false,
        crash: None,
        observed: Some(1),
        replayed_notarize: None,
        certified: true,
        finalize_at: 5,
        notarization_at: 4,
        local_early_leader: false,
        received_parent_view: 0,
        notarize_receipts: [0, 1, 2, 3]
            .into_iter()
            .map(|j| {
                (j != 1).then_some(NotarizeReceipt {
                    subject: 1,
                    issued_at: 2,
                })
            })
            .collect(),
    }
}

fn receipt(block: u64, context: u64, evidence: Evidence) -> Option<Receipt> {
    Some(Receipt {
        subject: Subject {
            block,
            parent: 7,
            context,
        },
        evidence,
    })
}

fn checks() -> Checks {
    Checks {
        parent_matches: true,
        context_matches: true,
        header_passed: true,
        execution_passed: true,
        boundary_passed: true,
    }
}

#[test]
fn inline_uses_a_prior_honest_notarizer_and_deferred_modes_use_the_finalizer() {
    for mode in [Mode::Inline, Mode::Deferred, Mode::Coded] {
        let members = [member(0), member(1), member(2), member(3)];
        let receipts = [
            None,
            receipt(1, 8, Evidence::Built(checks())),
            receipt(11, 8, Evidence::Verified(checks())),
            receipt(1, 8, Evidence::Verified(checks())),
        ];
        let round = Round {
            mode,
            subject: 1,
            finalized: Subject {
                block: 1,
                parent: 7,
                context: 8,
            },
        };
        assert_eq!(
            review_finalization(
                &round,
                &members,
                &[true, true, true, false],
                &receipts,
                &Binding,
                4
            ),
            Some(true)
        );
        let input = CertifiedApplicationWitness {
            round,
            members: members.into(),
            finalizers: vec![true, true, true, false],
            receipts: receipts.into(),
            n: 4,
        };
        assert!(certified_application_witness(&Binding, &input));
    }
}

#[test]
fn only_the_receipt_at_the_mode_specific_issuer_can_witness() {
    let mut members = [member(0), member(1), member(2), member(3)];
    // The last honest finalizer is slot 2. Its first earlier honest
    // notarizer is slot 1, with a different callback.
    members[2].notarize_receipts[1] = Some(NotarizeReceipt {
        subject: 1,
        issued_at: 2,
    });
    let mut round = Round {
        mode: Mode::Inline,
        subject: 1,
        finalized: Subject {
            block: 1,
            parent: 7,
            context: 8,
        },
    };
    let receipts = [None, receipt(1, 8, Evidence::Built(checks())), None, None];
    let finalizers = [true, true, true, false];
    assert_eq!(
        review_finalization(&round, &members, &finalizers, &receipts, &Binding, 4),
        Some(true),
    );
    round.mode = Mode::Deferred;
    assert_eq!(
        review_finalization(&round, &members, &finalizers, &receipts, &Binding, 4),
        None,
    );
}

#[test]
fn another_subject_and_optimism_do_not_justify_a_fresh_finalize_vote() {
    let members = [member(0), member(1), member(2), member(3)];
    let mut receipts = [
        None,
        receipt(1, 9, Evidence::Built(checks())),
        receipt(1, 8, Evidence::Optimistic),
        None,
    ];
    let mut round = Round {
        mode: Mode::Deferred,
        subject: 1,
        finalized: Subject {
            block: 1,
            parent: 7,
            context: 8,
        },
    };
    assert_eq!(
        review_finalization(
            &round,
            &members,
            &[true, true, true, false],
            &receipts,
            &Binding,
            4
        ),
        None
    );
    receipts[1] = receipt(2, 8, Evidence::Built(checks()));
    assert_eq!(
        review_finalization(
            &round,
            &members,
            &[true, true, true, false],
            &receipts,
            &Binding,
            4
        ),
        None
    );
    round.mode = Mode::Inline;
    assert_eq!(
        review_finalization(
            &round,
            &members,
            &[true, true, true, false],
            &receipts,
            &Binding,
            4
        ),
        None
    );
}

#[test]
fn late_notarization_share_does_not_admit_a_finalize_vote() {
    let mut members = [member(0), member(1), member(2), member(3)];
    let receipts = [None, receipt(1, 8, Evidence::Built(checks())), None, None];
    members[1].notarize_receipts[0] = Some(NotarizeReceipt {
        subject: 1,
        issued_at: 4,
    });
    let round = Round {
        mode: Mode::Coded,
        subject: 1,
        finalized: Subject {
            block: 1,
            parent: 7,
            context: 8,
        },
    };
    assert_eq!(
        review_finalization(
            &round,
            &members,
            &[true, true, true, false],
            &receipts,
            &Binding,
            4
        ),
        None
    );
}
#[test]
fn independent_finalize_bitmap_controls_the_admitted_quorum() {
    let mut members = [member(0), member(1), member(2), member(3)];
    members[1].certified = false;
    members[3].left = true;
    let receipts = [
        None,
        None,
        receipt(1, 8, Evidence::Verified(checks())),
        receipt(1, 8, Evidence::Built(checks())),
    ];
    let round = Round {
        mode: Mode::Deferred,
        subject: 1,
        finalized: Subject {
            block: 1,
            parent: 7,
            context: 8,
        },
    };
    assert_eq!(
        review_finalization(
            &round,
            &members,
            &[true, false, true, true],
            &receipts,
            &Binding,
            4
        ),
        Some(true)
    );
    assert_eq!(
        review_finalization(
            &round,
            &members,
            &[true, false, true, false],
            &receipts,
            &Binding,
            4
        ),
        None
    );
}

#[test]
fn fresh_witness_has_passed_all_checks_exhaustive() {
    for mode in [Mode::Inline, Mode::Deferred, Mode::Coded] {
        assert!(fresh_witness_has_passed_all_checks(
            &FreshWitnessHasPassedAllChecks {
                mode,
                evidence: Evidence::Optimistic
            }
        ));
        assert!(fresh_witness_has_passed_all_checks(
            &FreshWitnessHasPassedAllChecks {
                mode,
                evidence: Evidence::DurableOnly
            }
        ));
        for flags in 0u8..32 {
            let checks = Checks {
                parent_matches: flags & 1 != 0,
                context_matches: flags & 2 != 0,
                header_passed: flags & 4 != 0,
                execution_passed: flags & 8 != 0,
                boundary_passed: flags & 16 != 0,
            };
            assert!(fresh_witness_has_passed_all_checks(
                &FreshWitnessHasPassedAllChecks {
                    mode,
                    evidence: Evidence::Built(checks)
                }
            ));
            assert!(fresh_witness_has_passed_all_checks(
                &FreshWitnessHasPassedAllChecks {
                    mode,
                    evidence: Evidence::Verified(checks)
                }
            ));
        }
    }
}

#[test]
fn witness_transports_a_matching_subject_or_commitment_collision() {
    for block in [1, 11] {
        let input = FinalizedSubjectIsValid {
            mode: Mode::Inline,
            finalized: Subject {
                block: 1,
                parent: 7,
                context: 8,
            },
            receipt: receipt(block, 8, Evidence::Built(checks())).unwrap(),
        };
        assert!(finalized_subject_is_valid(&Binding, &input));
    }
}

#[test]
fn callback_checks_every_identity_component_and_preserves_the_verdict() {
    for flags in 0u64..16 {
        assert!(callback_preserves_checked_subject(
            &CallbackPreservesCheckedSubject {
                checked: CallbackSubject {
                    block: 0,
                    parent: 0,
                    context: 0
                },
                returned: CallbackSubject {
                    block: flags & 1,
                    parent: flags & 2,
                    context: flags & 4,
                },
                accepted: flags & 8 != 0,
            },
        ));
    }
}

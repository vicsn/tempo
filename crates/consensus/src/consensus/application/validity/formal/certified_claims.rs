//! Executable composition of certified quorum evidence and Tempo validity.

use commonware_verification_simplex::formal::quorum_model::Member;

use crate::{
    composition::{Round, review_finalization},
    formal::model::{Bind, Receipt},
};

/// A fresh certified subject has a checked application witness or exhibits a
/// commitment collision. The transcript supplies authentic, indexed shares
/// and honest application observations as described in the component scope.
pub(crate) fn certified_application_witness<T: Bind>(
    round: &Round,
    members: &[Member],
    finalizers: &[bool],
    receipts: &[Option<Receipt>],
    bind: &T,
    n: u32,
) -> bool {
    !matches!(
        review_finalization(round, members, finalizers, receipts, bind, n),
        Some(false)
    )
}

#[cfg(test)]
mod tests {
    use commonware_verification_simplex::formal::quorum_model::NotarizeReceipt;

    use super::*;
    use crate::formal::model::{Checks, Evidence, Mode, Subject};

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
        let members = [member(0), member(1), member(2), member(3)];
        let receipts = [
            None,
            receipt(1, 8, Evidence::Built(checks())),
            receipt(11, 8, Evidence::Verified(checks())),
            receipt(1, 8, Evidence::Verified(checks())),
        ];
        for mode in [Mode::Inline, Mode::Deferred, Mode::Coded] {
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
            assert!(certified_application_witness(
                &round,
                &members,
                &[true, true, true, false],
                &receipts,
                &Binding,
                4
            ));
        }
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
}

//! Authenticated share slots and application receipts for one fresh proposal.

use commonware_verification_simplex::{
    formal::environment::model::quorum::{Member, NotarizeReceipt, admitted_before},
    threshold::{max_faults_3f1, quorum_size},
};

use super::evidence::{Bind, Mode, Receipt, Subject, honest_vote, witness_vote};
use crate::formal::claims::{finalized_subject_is_valid, inputs::FinalizedSubjectIsValid};

/// Identities name the complete certified proposal within one committee
/// round. The separately supplied final subject permits checked transport.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct Round {
    pub(crate) mode: Mode,
    pub(crate) subject: u64,
    pub(crate) finalized: Subject,
}

fn review_receipt<T: Bind>(
    round: &Round,
    receipts: &[Option<Receipt>],
    bind: &T,
    signer: usize,
) -> Option<bool> {
    let Some(receipt) = &receipts[signer] else {
        return None;
    };
    if !honest_vote(round.mode, witness_vote(round.mode), receipt.evidence)
        || bind.commitment(receipt.subject.block) != round.subject
        || receipt.subject.parent != round.finalized.parent
        || receipt.subject.context != round.finalized.context
    {
        return None;
    }

    Some(finalized_subject_is_valid(
        bind,
        &FinalizedSubjectIsValid {
            mode: round.mode,
            finalized: round.finalized,
            receipt: *receipt,
        },
    ))
}

/// Counts only authenticated shares of the indicated certificate. The same
/// committee slot determines the fault count in both certification phases.
struct Review {
    shares: u32,
    faults: u32,
    witness: bool,
}

impl Review {
    fn new() -> Self {
        Self {
            shares: 0,
            faults: 0,
            witness: false,
        }
    }

    fn record(self, faulty: bool, share: bool, witness: bool) -> Self {
        Self {
            shares: self.shares.saturating_add(share as u32),
            faults: self.faults.saturating_add(faulty as u32),
            witness: self.witness || witness,
        }
    }

    fn admitted(self, f: u32, q: u32) -> Option<bool> {
        if self.shares >= q && self.faults <= f {
            Some(self.witness)
        } else {
            None
        }
    }
}

fn prior_share(receipt: &Option<NotarizeReceipt>, subject: u64, admitted_at: u64) -> bool {
    matches!(receipt, Some(share)
        if share.subject == subject && share.issued_at < admitted_at)
}

/// Searches the honest finalizer's prior notarization. Timing and subject
/// come from that finalizer's Commonware transcript, with faults attributed
/// by the common committee index.
fn review_prior<T: Bind>(
    round: &Round,
    members: &[Member],
    receipts: &[Option<Receipt>],
    bind: &T,
    finalizer: &Member,
    f: u32,
    q: u32,
) -> Option<bool> {
    let mut review = Review::new();
    let mut i = 0;
    while i < members.len() {
        let faulty = members[i].faulty;
        let share = prior_share(
            &finalizer.notarize_receipts[i],
            round.subject,
            finalizer.notarization_at,
        );
        let witness = if share && !faulty {
            match review_receipt(round, receipts, bind, i) {
                Some(witness) => witness,
                None => return None,
            }
        } else {
            false
        };
        review = review.record(faulty, share, witness);
        i += 1;
    }
    review.admitted(f, q)
}

fn review_member<T: Bind>(
    round: &Round,
    members: &[Member],
    receipts: &[Option<Receipt>],
    bind: &T,
    member: &Member,
    signer: usize,
    n: u32,
    f: u32,
    q: u32,
) -> Option<bool> {
    // In the pinned MatchingNotarization query the local signing slot
    // starts unreserved and contains only this observed certificate.
    if !member.certified
        || !matches!(member.observed, Some(id) if id == round.subject)
        || member.notarize_receipts.len() != members.len()
        || !admitted_before(member, round.subject, n, q)
    {
        return None;
    }
    match round.mode {
        Mode::Inline => review_prior(round, members, receipts, bind, member, f, q),
        Mode::Deferred | Mode::Coded => review_receipt(round, receipts, bind, signer),
    }
}

fn review_finalize_share<T: Bind>(
    round: &Round,
    members: &[Member],
    receipts: &[Option<Receipt>],
    bind: &T,
    member: &Member,
    signer: usize,
    share: bool,
    n: u32,
    f: u32,
    q: u32,
) -> Option<bool> {
    if !share {
        return Some(false);
    }
    if !member.left {
        return None;
    }
    if member.faulty {
        return Some(false);
    }
    review_member(round, members, receipts, bind, member, signer, n, f, q)
}

/// Admits an independently attributed finalize quorum before asserting that
/// an honest issuer supplies a checked witness or commitment collision.
pub(crate) fn review_finalization<T: Bind>(
    round: &Round,
    members: &[Member],
    finalizers: &[bool],
    receipts: &[Option<Receipt>],
    bind: &T,
    n: u32,
) -> Option<bool> {
    if n == 0
        || members.len() != n as usize
        || finalizers.len() != n as usize
        || receipts.len() != n as usize
        || bind.commitment(round.finalized.block) != round.subject
    {
        return None;
    }
    let f = max_faults_3f1(n);
    let q = quorum_size(n, f);
    let mut review = Review::new();
    let mut i = 0;
    while i < members.len() {
        let member = &members[i];
        let share = finalizers[i];
        let witness = match review_finalize_share(
            round, members, receipts, bind, member, i, share, n, f, q,
        ) {
            Some(witness) => witness,
            None => return None,
        };
        review = review.record(member.faulty, share, witness);
        i += 1;
    }
    review.admitted(f, q)
}

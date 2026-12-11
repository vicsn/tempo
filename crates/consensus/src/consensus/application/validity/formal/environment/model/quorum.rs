//! Authenticated share slots and application receipts for one fresh proposal.

use commonware_verification_simplex::formal::environment::model::quorum::{
    Member, matching_witness,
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
    if signer >= receipts.len() {
        return None;
    }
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

/// Uses the attributed honest issuer to select the application receipt.
/// Receipt slots are authenticated by the same committee indices as the votes.
pub(crate) fn review_finalization<T: Bind>(
    round: &Round,
    members: &[Member],
    finalizers: &[bool],
    receipts: &[Option<Receipt>],
    bind: &T,
    n: u32,
) -> Option<bool> {
    if receipts.len() != members.len() || bind.commitment(round.finalized.block) != round.subject {
        return None;
    }
    let Some(witness) = matching_witness(n, members, finalizers, round.subject) else {
        return None;
    };
    let signer = match round.mode {
        Mode::Inline => witness.notarizer,
        Mode::Deferred | Mode::Coded => witness.finalizer,
    };
    review_receipt(round, receipts, bind, signer)
}

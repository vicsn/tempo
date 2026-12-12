//! Executable validity claims for fresh finalized proposals.

use crate::validity::CallbackSubject;

use super::environment::model::{
    Bind, Evidence, honest_vote, quorum::review_finalization, witness_vote,
};

#[path = "claims/inputs.rs"]
pub mod inputs;

/// **Fresh certification has a checked witness or a collision.** (Safety.) If `input`
/// supplies an admissible finalize quorum and its corresponding observations, the
/// selected witness clears every check or opens a collision under `bind`. Inline uses
/// a prior notarizer. Deferred and coded modes use the honest finalizer's own receipt.
/// Depends 82% on trusted code (statement 30%, assumptions 52%, plumbing 0%) of 179 lines.
pub(crate) fn certified_application_witness<T: Bind>(
    bind: &T,
    input: &inputs::CertifiedApplicationWitness,
) -> bool {
    !matches!(
        review_finalization(
            &input.round,
            &input.members,
            &input.finalizers,
            &input.receipts,
            bind,
            input.n,
        ),
        Some(false)
    )
}

/// **The checked subject matches the finalized block or reveals a collision.** (Safety.)
/// When `input` supplies an eligible witness for the finalized parent, context and
/// commitment under `bind`, either the finalized block passed every check or a distinct
/// observed block opened the same commitment. This links a witness to a specific block.
/// Depends 72% on trusted code (statement 33%, assumptions 39%, plumbing 0%) of 114 lines.
pub(crate) fn finalized_subject_is_valid<T: Bind>(
    bind: &T,
    input: &inputs::FinalizedSubjectIsValid,
) -> bool {
    let mode = input.mode;
    let finalized = &input.finalized;
    let receipt = &input.receipt;
    let observed = &receipt.subject;
    let returned = CallbackSubject {
        block: bind.commitment(observed.block),
        parent: observed.parent,
        context: observed.context,
    };
    let expected = CallbackSubject {
        block: bind.commitment(finalized.block),
        parent: finalized.parent,
        context: finalized.context,
    };
    let Some(evidence) = returned.accept(&expected, receipt.evidence) else {
        return true;
    };
    if !honest_vote(mode, witness_vote(mode), evidence) {
        return true;
    }
    if observed.block != finalized.block {
        return returned.block == expected.block;
    }
    match evidence {
        Evidence::Built(c) | Evidence::Verified(c) => {
            c.parent_matches
                && c.context_matches
                && c.header_passed
                && c.execution_passed
                && c.boundary_passed
        }
        Evidence::Optimistic | Evidence::DurableOnly => false,
    }
}

/// **Fresh witnesses pass every check.** (Safety.) If the vote selected by the mode in
/// `input` admits its evidence, that evidence records a passing parent, context, header,
/// execution and boundary check. Optimistic notarization and durability-only certification
/// cannot serve as that witness.
/// Depends 76% on trusted code (statement 22%, assumptions 54%, plumbing 0%) of 82 lines.
pub(crate) fn fresh_witness_has_passed_all_checks(
    input: &inputs::FreshWitnessHasPassedAllChecks,
) -> bool {
    let inputs::FreshWitnessHasPassedAllChecks { mode, evidence } = *input;
    if !honest_vote(mode, witness_vote(mode), evidence) {
        return true;
    }
    match evidence {
        Evidence::Built(checks) | Evidence::Verified(checks) => {
            checks.parent_matches
                && checks.context_matches
                && checks.header_passed
                && checks.execution_passed
                && checks.boundary_passed
        }
        Evidence::Optimistic | Evidence::DurableOnly => false,
    }
}

/// **An execution callback is specific to its checked subject.** (Safety.)
/// The executor's verdict is forwarded unmodified exactly when the callback's
/// block, parent and full consensus context match the pending request.
/// Depends 46% on trusted code (statement 46%, assumptions 0%, plumbing 0%) of 28 lines.
pub(crate) fn callback_preserves_checked_subject(
    input: &inputs::CallbackPreservesCheckedSubject,
) -> bool {
    let checked = &input.checked;
    let returned = &input.returned;
    let same_subject = checked.block == returned.block
        && checked.parent == returned.parent
        && checked.context == returned.context;
    match returned.accept(checked, input.accepted) {
        Some(accepted) => same_subject && accepted == input.accepted,
        None => !same_subject,
    }
}

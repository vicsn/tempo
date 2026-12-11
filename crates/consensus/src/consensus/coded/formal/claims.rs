#[path = "claims/inputs.rs"]
pub(crate) mod inputs;

#[path = "claims/terms.rs"]
mod terms;

use super::super::parent_binding::{execution_parent_matches, parent_matches};
use super::environment::{
    commonware::{
        is_inferred_reproposal_at_certify, is_valid_reproposal_at_verify, verify_proposal,
    },
    harness::application_accepts,
    model,
};
use terms::binds_or_collides;

/// **Decoding compares the execution parent and the block named by the commitment.** (Safety
/// and liveness.) The digest predicate accepts exactly when the decoded execution parent equals
/// the committed block. The decoder uses the predicate before accepting a coded candidate.
/// Depends 57% on trusted code (statement 57%, assumptions 0%, plumbing 0%) of 14 lines.
pub(crate) fn decoded_parent_digest_matches(input: &inputs::DecodedParentDigestMatches) -> bool {
    let inputs::DecodedParentDigestMatches {
        execution_parent,
        committed_block,
    } = *input;
    execution_parent_matches(&execution_parent, &committed_block)
        == (execution_parent == committed_block)
}

/// **Application acceptance binds the full selected parent.** (Safety.) Acceptance requires the
/// same view, all four coding commitment fields and the selected execution digest. Matching the
/// execution digest alone leaves the coding commitment underconstrained.
/// Depends 58% on trusted code (statement 37%, assumptions 21%, plumbing 0%) of 38 lines.
pub(crate) fn accepted_parent_is_selected(input: &inputs::AcceptedParentIsSelected) -> bool {
    let inputs::AcceptedParentIsSelected {
        ref embedded,
        ref selected,
        execution_parent,
    } = *input;
    !parent_matches(embedded, selected, &execution_parent, &embedded.1.block)
        || (embedded.0 == selected.0
            && embedded.1.block == selected.1.block
            && embedded.1.root == selected.1.root
            && embedded.1.context == selected.1.context
            && embedded.1.config == selected.1.config
            && execution_parent == selected.1.block)
}

/// **Both threshold quorums include honest votes.** (Safety.) When both thresholds exceed the
/// fault bound and the independent Byzantine participation counts stay within it, each count is
/// strictly below its threshold. The two honest votes may come from different signers.
/// Depends 100% on trusted code (statement 100%, assumptions 0%, plumbing 0%) of 15 lines.
pub(crate) fn quorums_include_honest_votes(input: &inputs::QuorumsIncludeHonestVotes) -> bool {
    let inputs::QuorumsIncludeHonestVotes {
        ref quorum,
        notarize_byzantine,
        finalize_byzantine,
    } = *input;
    if quorum.notarize <= quorum.fault_bound
        || quorum.finalize <= quorum.fault_bound
        || notarize_byzantine > quorum.fault_bound
        || finalize_byzantine > quorum.fault_bound
    {
        return true;
    }
    notarize_byzantine < quorum.notarize && finalize_byzantine < quorum.finalize
}

/// **Fresh finality binds the selected parent or yields a context collision.** (Safety.) If
/// both quorum bounds exceed the fault bound, the context tags match the advertised and
/// reconstructed commitments, those commitments agree, and the selected application path
/// accepts, the fetched and embedded parents bind the selected parent and execution digest, or
/// the distinct parents have the same context tag. This also covers certification without a
/// local gate.
/// Depends 91% on trusted code (statement 27%, assumptions 11%, plumbing 53%) of 182 lines.
pub(crate) fn fresh_finality_binds_parent<THash: model::ContextHash>(
    hash: &THash,
    input: &inputs::FreshFinalityBindsParent,
) -> bool {
    let inputs::FreshFinalityBindsParent {
        ref advertised,
        active_config,
        ref candidate,
        ref selected,
        uses_embedded_context,
        ref quorum,
    } = *input;
    // A matching notarization and finalization with these thresholds each has an honest
    // witness. The independent certificate, roster and honest-behavior assumptions are above.
    if quorum.notarize <= quorum.fault_bound || quorum.finalize <= quorum.fault_bound {
        return true;
    }
    let selected_tag = hash.hash(selected);
    let embedded_tag = hash.hash(&candidate.context);
    if !matches!(
        verify_proposal(advertised, &selected.parent.1, active_config, selected_tag),
        Ok(false)
    ) {
        return true;
    }

    let local_accepted = application_accepts(candidate, selected, advertised, embedded_tag);
    let embedded_accepted =
        application_accepts(candidate, &candidate.context, advertised, embedded_tag);
    if (uses_embedded_context && !embedded_accepted) || (!uses_embedded_context && !local_accepted)
    {
        return true;
    }

    binds_or_collides(candidate, selected, embedded_tag, selected_tag)
}

/// **The re-proposal routes require the epoch boundary.** (Safety and liveness.)
/// Verify-time eligibility also requires reusing the exact parent commitment
/// and the active config. Embedded-context certification infers the route
/// from a strictly later view in the same epoch.
/// Depends 100% on trusted code (statement 30%, assumptions 13%, plumbing 57%) of 93 lines.
pub(crate) fn reproposal_routing(input: &inputs::ReproposalRouting) -> bool {
    let eligible =
        matches!(
            verify_proposal(
                &input.payload,
                &input.parent,
                input.active_config,
                input.selected_tag
            ),
            Ok(true)
        ) && is_valid_reproposal_at_verify(input.block_height, input.last_in_verify_epoch);
    let inferred = is_inferred_reproposal_at_certify(
        input.block_height,
        input.last_in_embedded_epoch,
        input.embedded_epoch,
        input.embedded_view,
        input.certify_epoch,
        input.certify_view,
    );
    eligible
        == (input.payload.eq(&input.parent)
            && input.payload.config == input.active_config
            && matches!(input.last_in_verify_epoch, Some(height) if height == input.block_height))
        && inferred
            == (input.embedded_epoch == input.certify_epoch
                && input.embedded_view < input.certify_view
                && matches!(input.last_in_embedded_epoch, Some(height) if height == input.block_height))
}

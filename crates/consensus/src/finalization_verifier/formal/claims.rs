//! Executable claims over follower policy.

#[path = "claims/inputs.rs"]
pub(crate) mod inputs;

use super::{super::rules, environment::model};

/// **Successor-epoch finality uses its installed boundary key.** (Safety.) If the boundary
/// installs and the certificate names its successor, acceptance requires a valid body, matching
/// digest and epoch, and authentication by the boundary key. The old fallback may itself
/// approve the certificate.
/// Depends 56% on trusted code (statement 35%, assumptions 21%, plumbing 0%) of 112 lines.
pub(crate) fn finality_after_boundary(input: &inputs::FinalityAfterBoundary) -> bool {
    let inputs::FinalityAfterBoundary {
        ref boundary,
        cert_epoch,
        block_epoch,
        body_valid,
        digest_matches,
        boundary_key_valid,
        fallback_key_valid,
    } = *input;
    if !boundary.installs() || cert_epoch != boundary.next_epoch {
        return true;
    }
    let Some(scope) = rules::boundary_scope(boundary.next_epoch, boundary.outcome_epoch) else {
        return false;
    };
    let registered = if cert_epoch == scope {
        rules::registered(Some((boundary_key_valid, false)))
    } else {
        None
    };
    let accepted = body_valid
        && matches!(
            rules::authenticate_bound_block(digest_matches, block_epoch, cert_epoch, || {
                match rules::select_scheme(registered, cert_epoch, 0, || fallback_key_valid) {
                    Some((true, _)) => Ok(()),
                    _ => Err(()),
                }
            }),
            Ok(())
        );
    !accepted
        || (boundary.tip_valid
            && boundary.linked
            && body_valid
            && digest_matches
            && matches!(block_epoch, Some(epoch) if epoch == cert_epoch)
            && boundary_key_valid)
}

/// **Accepted finality binds its block and epoch.** (Safety.) The selected
/// verifier must authenticate the certificate, its payload must match the block,
/// and the block must lie in the certificate's epoch. A key from another scope
/// or a mismatch between the body and header must not establish finality.
/// Depends 50% on trusted code (statement 50%, assumptions 0%, plumbing 0%) of 66 lines.
pub(crate) fn binds_finality(input: &inputs::BindsFinality) -> bool {
    let inputs::BindsFinality {
        body_valid,
        digest_matches,
        block_epoch,
        certificate_epoch,
        registered_signature_valid,
        fallback_from_epoch,
        fallback_signature_valid,
    } = *input;
    !body_valid
        || !matches!(
            rules::authenticate_bound_block(digest_matches, block_epoch, certificate_epoch, || {
                let selected = rules::select_scheme(
                    registered_signature_valid,
                    certificate_epoch,
                    fallback_from_epoch,
                    || fallback_signature_valid,
                );
                match selected {
                    Some((true, _)) => Ok(()),
                    _ => Err(()),
                }
            }),
            Ok(())
        )
        || (digest_matches
            && matches!(block_epoch, Some(epoch) if epoch == certificate_epoch)
            && match registered_signature_valid {
                Some(valid) => valid,
                None => certificate_epoch >= fallback_from_epoch && fallback_signature_valid,
            })
}

/// **Boundary installation binds the authenticated transition.** (Safety and liveness.)
/// An accepted tip installs a DKG outcome at its own block or an authenticated ancestor
/// precisely when that block ends an epoch and the outcome describes the next epoch.
/// Otherwise a peer could install a verifier without authenticating its introduction.
/// Depends 76% on trusted code (statement 43%, assumptions 33%, plumbing 0%) of 42 lines.
pub(crate) fn binds_boundary(input: &inputs::BindsBoundary) -> bool {
    let inputs::BindsBoundary {
        accepted_tip,
        bound_to_tip,
        height,
        epoch_end,
        next_epoch,
        claimed,
    } = *input;
    model::install_boundary(
        accepted_tip,
        bound_to_tip,
        height,
        epoch_end,
        next_epoch,
        claimed,
    ) == (accepted_tip && bound_to_tip && height == epoch_end && next_epoch == claimed)
}

/// **A rotation supersedes later fallback scopes.** (Safety and liveness.)
/// A rotation removes every fallback in its epoch range while preserving
/// scopes already authenticated for their epoch and earlier fallback scopes.
/// Marshal can still check historical finalizations using retained scopes.
/// Depends 73% on trusted code (statement 73%, assumptions 0%, plumbing 0%) of 11 lines.
pub(crate) fn retires_fallbacks(input: &inputs::RetiresFallbacks) -> bool {
    let inputs::RetiresFallbacks {
        fallback,
        scope,
        rotation,
    } = *input;
    rules::retain_scope(fallback, scope, rotation) != (fallback && scope >= rotation)
}

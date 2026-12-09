//! Executable claims over follower policy.

use crate::{model, rules};

/// **Accepted finality binds its block and epoch.** (Safety.) The selected
/// verifier must authenticate the certificate, its payload must match the block,
/// and the block must lie in the certificate's epoch. A key from another scope
/// or a mismatch between the body and header must not establish finality.
pub fn binds_finality(
    body_valid: bool,
    digest_matches: bool,
    block_epoch: Option<u64>,
    certificate_epoch: u64,
    registered_signature_valid: Option<bool>,
    fallback_from_epoch: u64,
    fallback_signature_valid: bool,
) -> bool {
    !model::accept(
        body_valid,
        digest_matches,
        block_epoch,
        certificate_epoch,
        registered_signature_valid,
        fallback_from_epoch,
        fallback_signature_valid,
    ) || (body_valid
        && digest_matches
        && match block_epoch {
            Some(epoch) => epoch == certificate_epoch,
            None => false,
        }
        && match registered_signature_valid {
            Some(valid) => valid,
            None => certificate_epoch >= fallback_from_epoch && fallback_signature_valid,
        })
}

/// **Boundary installation binds the authenticated transition.** (Safety and liveness.)
/// An accepted tip installs a DKG outcome at its own block or an authenticated ancestor
/// precisely when that block ends an epoch and the outcome describes the next epoch.
/// Otherwise a peer could install a verifier without authenticating its introduction.
pub fn binds_boundary(
    accepted_tip: bool,
    bound_to_tip: bool,
    height: u64,
    epoch_end: u64,
    next_epoch: u64,
    claimed: u64,
) -> bool {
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
pub fn retires_fallbacks(fallback: bool, scope: u64, rotation: u64) -> bool {
    rules::retain_scope(fallback, scope, rotation) != (fallback && scope >= rotation)
}

/// A later certificate for the newly installed epoch can only pass under its
/// boundary key, even when the previously configured fallback would approve it.
pub fn finality_after_boundary(
    boundary: &model::Boundary,
    cert_epoch: u64,
    block_epoch: Option<u64>,
    body_valid: bool,
    digest_matches: bool,
    boundary_key_valid: bool,
    fallback_key_valid: bool,
) -> bool {
    if !boundary.installs() || cert_epoch != boundary.next_epoch {
        return true;
    }
    let registered = if cert_epoch == boundary.outcome_epoch {
        Some(boundary_key_valid)
    } else {
        None
    };
    !model::accept(
        body_valid,
        digest_matches,
        block_epoch,
        cert_epoch,
        registered,
        0,
        fallback_key_valid,
    ) || (boundary.tip_valid
        && boundary.linked
        && body_valid
        && digest_matches
        && matches!(block_epoch, Some(epoch) if epoch == cert_epoch)
        && boundary_key_valid)
}

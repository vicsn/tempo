//! Certificate and boundary inputs at the verifier's environment boundary.
//!
//! Body validity, digest equality, height mapping, signature verification, and block
//! provenance are observations supplied by production dependencies. A successful
//! signature must authenticate the proposal under the selected key. Digest equality
//! must bind the recomputed header, and the block-body check must bind its body.
//! Marshal updates must come from verified finalizations or their authenticated
//! ancestry. Header stream chunks must be anchored to the verified tip's hash chain.
//! Startup trusts the configured or locally persisted anchor and the startup checks.

use super::super::super::rules;

pub(crate) fn accept(
    body_valid: bool,
    digest_matches: bool,
    block_epoch: Option<u64>,
    certificate_epoch: u64,
    registered_signature_valid: Option<bool>,
    fallback_from_epoch: u64,
    fallback_signature_valid: bool,
) -> bool {
    if !body_valid {
        return false;
    }
    match rules::bind_block(digest_matches, block_epoch, certificate_epoch) {
        rules::Binding::Match => match registered_signature_valid {
            Some(valid) => valid,
            None => {
                rules::allows_fallback(certificate_epoch, fallback_from_epoch)
                    && fallback_signature_valid
            }
        },
        _ => false,
    }
}

// A live boundary delivery is justified by an independently accepted certificate and by
// the boundary's inclusion as that block or an authenticated ancestor. These are separate
// prerequisites so an upstream announcement alone never becomes installation authority.
pub(crate) fn install_boundary(
    accepted_tip: bool,
    bound_to_tip: bool,
    height: u64,
    epoch_end: u64,
    next_epoch: u64,
    outcome_epoch: u64,
) -> bool {
    if !(accepted_tip && bound_to_tip) {
        return false;
    }
    rules::is_epoch_end(height, epoch_end) && rules::binds_outcome(next_epoch, outcome_epoch)
}

/// The authenticated tip and a boundary on its ancestry are separate inputs.
/// `next_epoch` and `epoch_end` are supplied by the configured height mapping.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct Boundary {
    pub tip_valid: bool,
    pub linked: bool,
    pub height: u64,
    pub epoch_end: u64,
    pub next_epoch: u64,
    pub outcome_epoch: u64,
}

impl Boundary {
    pub fn installs(&self) -> bool {
        install_boundary(
            self.tip_valid,
            self.linked,
            self.height,
            self.epoch_end,
            self.next_epoch,
            self.outcome_epoch,
        )
    }
}

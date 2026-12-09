//! Owned inputs quantified over by the claims.

use super::super::environment::model;

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct BindsFinality {
    pub(crate) body_valid: bool,
    pub(crate) digest_matches: bool,
    pub(crate) block_epoch: Option<u64>,
    pub(crate) certificate_epoch: u64,
    pub(crate) registered_signature_valid: Option<bool>,
    pub(crate) fallback_from_epoch: u64,
    pub(crate) fallback_signature_valid: bool,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct BindsBoundary {
    pub(crate) accepted_tip: bool,
    pub(crate) bound_to_tip: bool,
    pub(crate) height: u64,
    pub(crate) epoch_end: u64,
    pub(crate) next_epoch: u64,
    pub(crate) claimed: u64,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct RetiresFallbacks {
    pub(crate) fallback: bool,
    pub(crate) scope: u64,
    pub(crate) rotation: u64,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct FinalityAfterBoundary {
    pub(crate) boundary: model::Boundary,
    pub(crate) cert_epoch: u64,
    pub(crate) block_epoch: Option<u64>,
    pub(crate) body_valid: bool,
    pub(crate) digest_matches: bool,
    pub(crate) boundary_key_valid: bool,
    pub(crate) fallback_key_valid: bool,
}

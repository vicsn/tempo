//! Owned inputs quantified over by the claims.

use super::super::environment::model;

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct DecodedParentDigestMatches {
    pub(crate) execution_parent: u64,
    pub(crate) committed_block: u64,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct AcceptedParentIsSelected {
    pub(crate) embedded: model::Parent,
    pub(crate) selected: model::Parent,
    pub(crate) execution_parent: u64,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct QuorumsIncludeHonestVotes {
    pub(crate) quorum: model::Quorum,
    pub(crate) notarize_byzantine: u16,
    pub(crate) finalize_byzantine: u16,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct FreshFinalityBindsParent {
    pub(crate) advertised: model::Commitment,
    pub(crate) active_config: u64,
    pub(crate) candidate: model::Reconstruction,
    pub(crate) selected: model::Context,
    pub(crate) uses_embedded_context: bool,
    pub(crate) quorum: model::Quorum,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct ReproposalRouting {
    pub(crate) payload: model::Commitment,
    pub(crate) parent: model::Commitment,
    pub(crate) active_config: u64,
    pub(crate) selected_tag: u64,
    pub(crate) block_height: u64,
    pub(crate) last_in_verify_epoch: Option<u64>,
    pub(crate) last_in_embedded_epoch: Option<u64>,
    pub(crate) embedded_epoch: u64,
    pub(crate) embedded_view: u64,
    pub(crate) certify_epoch: u64,
    pub(crate) certify_view: u64,
}

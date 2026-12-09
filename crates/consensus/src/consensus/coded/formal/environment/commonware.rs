//! Projections of the release's proposal and reconstructed-block validation.

use super::model::{Commitment, Context};

#[path = "commonware/decisions.rs"]
mod decisions;

pub(crate) use decisions::{
    is_inferred_reproposal_at_certify, is_valid_reproposal_at_verify, validate_block,
    verify_proposal,
};

pub(crate) enum ProposalError {
    CodingConfig,
    ContextDigest,
}

pub(crate) enum BlockError {
    Commitment,
    ParentCommitment,
    Epoch,
    ParentDigest,
    Height,
    ContextDigest,
    Context,
}

use super::super::super::parent_binding::parent_matches;
use super::{commonware::validate_block, model};

/// Both Commonware certification paths validate before invoking the application.
pub(crate) fn application_accepts(
    candidate: &model::Reconstruction,
    context: &model::Context,
    advertised: &model::Commitment,
    embedded_tag: u64,
) -> bool {
    matches!(
        validate_block(
            &candidate.commitment,
            &candidate.fetched_parent,
            context,
            advertised,
            &context.parent.1,
            candidate.execution_parent,
            candidate.parent_height,
            candidate.height,
            candidate.mapped_epoch,
            &candidate.context,
            embedded_tag,
        ),
        Ok(())
    ) && parent_matches(
        &candidate.context.parent,
        &context.parent,
        &candidate.execution_parent,
        &candidate.context.parent.1.block,
    )
}

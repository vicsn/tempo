use super::super::super::parent_binding::parent_matches;
use super::model;

/// Commonware checks the exact fetched parent before passing the candidate to the application.
pub(crate) fn application_accepts(
    candidate: &model::Reconstruction,
    parent: &model::Parent,
) -> bool {
    candidate.fetched_parent.eq(&parent.1)
        && parent_matches(
            &candidate.context.parent,
            parent,
            &candidate.execution_parent,
            &candidate.context.parent.1.block,
        )
}

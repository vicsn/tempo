use super::super::environment::model;

pub(in super::super) fn same_commitment(a: &model::Commitment, b: &model::Commitment) -> bool {
    a.block == b.block && a.root == b.root && a.context == b.context && a.config == b.config
}

/// The finality conclusion, defined independently of the production parent predicate.
pub(in super::super) fn binds_or_collides(
    candidate: &model::Reconstruction,
    selected: &model::Context,
    embedded_tag: u64,
    selected_tag: u64,
) -> bool {
    let embedded = &candidate.context.parent;
    let selected = &selected.parent;
    let same_parent = embedded.0 == selected.0 && same_commitment(&embedded.1, &selected.1);
    (same_parent
        && same_commitment(&candidate.fetched_parent, &selected.1)
        && candidate.execution_parent == selected.1.block)
        || (!same_parent && embedded_tag == selected_tag)
}

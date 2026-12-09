//! Parent checks shared by coded decoding and the application boundary.

/// Whether the execution parent is the block named by the coded parent.
pub(super) fn execution_parent_matches<TDigest: PartialEq>(
    execution_parent: &TDigest,
    committed_block: &TDigest,
) -> bool {
    execution_parent.eq(committed_block)
}

/// Checks the pair in the candidate against the independently supplied consensus parent,
/// before either commitment is reduced to an execution digest.
pub(super) fn parent_matches<TView: PartialEq, TCommitment: PartialEq, TDigest: PartialEq>(
    embedded: &(TView, TCommitment),
    selected: &(TView, TCommitment),
    execution_parent: &TDigest,
    embedded_block: &TDigest,
) -> bool {
    embedded.0 == selected.0
        && embedded.1 == selected.1
        && execution_parent_matches(execution_parent, embedded_block)
}

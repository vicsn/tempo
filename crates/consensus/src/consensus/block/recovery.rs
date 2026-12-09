//! Wire provenance for decoded consensus blocks.

/// Keeps the original encoding only if the decoder consumed it all.
pub(super) fn retain_wire<T>(unread: usize, original: T) -> Option<T> {
    if unread == 0 { Some(original) } else { None }
}

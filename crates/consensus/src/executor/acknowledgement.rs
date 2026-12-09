//! The height bounds for releasing finalized deliveries to marshal.

/// Caps the durability lookup at the last tracked-finalized pending block.
pub(super) fn lookup_limit(lowest: u64, highest: u64, finalized: u64) -> Option<u64> {
    if lowest > finalized {
        return None;
    }
    Some(if highest < finalized {
        highest
    } else {
        finalized
    })
}

/// A matching persisted block within the lookup bound permits release through its height.
pub(super) fn covers_prefix(limit: u64, persisted: u64, matches_pending: bool) -> bool {
    persisted <= limit && matches_pending
}

/// A delivery at or below tracked finality must match the canonical execution block.
pub(super) fn requires_canonical_match(delivered: u64, tracked_finalized: u64) -> bool {
    delivered <= tracked_finalized
}

//! Matches durability responses to pending finalized deliveries.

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

/// Returns the endpoint to drain when the response matches the pending entry at
/// its height and falls within the range used for the lookup.
pub(super) fn release_endpoint<H: PartialEq>(
    lowest: u64,
    limit: u64,
    persisted: u64,
    persisted_digest: H,
    pending_digest: Option<H>,
) -> Option<u64> {
    if persisted < lowest || persisted > limit {
        return None;
    }
    let Some(pending_digest) = pending_digest else {
        return None;
    };
    if persisted_digest == pending_digest {
        Some(persisted)
    } else {
        None
    }
}

/// A delivery at or below tracked finality must match the canonical execution block.
pub(super) fn requires_canonical_match(delivered: u64, tracked_finalized: u64) -> bool {
    delivered <= tracked_finalized
}

/// Whether an already executed delivery can enter the pending acknowledgement queue.
pub(super) fn admits_redelivery<H: PartialEq>(
    delivered: u64,
    tracked_finalized: u64,
    delivered_digest: H,
    canonical: Option<H>,
) -> bool {
    if !requires_canonical_match(delivered, tracked_finalized) {
        return true;
    }
    matches!(canonical, Some(digest) if H::eq(&digest, &delivered_digest))
}

/// Split the ordered pending entries into a released prefix and the retained suffix.
/// `split_off` returns the entries below the key and the entries at or above it.
pub(super) fn drain_prefix<T>(
    pending: T,
    endpoint: u64,
    split_off: impl FnOnce(T, u64) -> (T, T),
    empty: T,
) -> (T, T) {
    match endpoint.checked_add(1) {
        Some(next) => split_off(pending, next),
        None => (pending, empty),
    }
}

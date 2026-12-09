//! Policy for binding certificates and epoch transitions.

/// The relationship between the certificate and the supplied block.
pub(crate) enum Binding {
    Match,
    DigestMismatch,
    HeightOutOfRange,
    EpochMismatch(u64),
}

/// Check the signed payload and its epoch against the block.
pub(crate) fn bind_block(
    digest_matches: bool,
    block_epoch: Option<u64>,
    certificate_epoch: u64,
) -> Binding {
    if !digest_matches {
        return Binding::DigestMismatch;
    }
    match block_epoch {
        None => Binding::HeightOutOfRange,
        Some(epoch) if epoch == certificate_epoch => Binding::Match,
        Some(epoch) => Binding::EpochMismatch(epoch),
    }
}

/// Whether an unregistered epoch can use the active network identity.
pub(crate) fn allows_fallback(certificate_epoch: u64, identity_from_epoch: u64) -> bool {
    certificate_epoch >= identity_from_epoch
}

/// Preserve authenticated schemes and speculative schemes from before the rotation.
pub(crate) fn retain_scope(fallback: bool, epoch: u64, rotation_epoch: u64) -> bool {
    !fallback || epoch < rotation_epoch
}

/// Whether the block ends its epoch and can introduce a verifier.
pub(crate) fn is_epoch_end(height: u64, last_height: u64) -> bool {
    height == last_height
}

/// Whether a boundary's DKG outcome describes the expected epoch.
pub(crate) fn binds_outcome(expected_epoch: u64, outcome_epoch: u64) -> bool {
    expected_epoch == outcome_epoch
}

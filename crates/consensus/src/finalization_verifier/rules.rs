//! Policy for binding certificates and epoch transitions.

/// Preserve authenticated schemes and speculative schemes from before the rotation.
pub(crate) fn retain_scope(fallback: bool, epoch: u64, rotation_epoch: u64) -> bool {
    !fallback || epoch < rotation_epoch
}

/// Whether the block ends its epoch and can introduce a verifier.
pub(crate) fn is_epoch_end(height: u64, last_height: u64) -> bool {
    height == last_height
}

/// Routes a certificate to its registered key or the active fallback.
pub(crate) fn select_scheme<S>(
    registered: Option<S>,
    certificate_epoch: u64,
    fallback_from_epoch: u64,
    fallback: impl FnOnce() -> S,
) -> Option<(S, bool)> {
    match registered {
        Some(scheme) => Some((scheme, false)),
        None if certificate_epoch >= fallback_from_epoch => Some((fallback(), true)),
        None => None,
    }
}

/// Errors from binding a decoded certificate and authenticating it.
pub(crate) enum VerificationError<E> {
    DigestMismatch,
    HeightOutOfRange,
    EpochMismatch(u64),
    Authentication(E),
}

/// Authenticate a decoded certificate only after it binds its block and epoch.
pub(crate) fn authenticate_bound_block<E>(
    digest_matches: bool,
    block_epoch: Option<u64>,
    certificate_epoch: u64,
    verify: impl FnOnce() -> Result<(), E>,
) -> Result<(), VerificationError<E>> {
    if !digest_matches {
        return Err(VerificationError::DigestMismatch);
    }
    match block_epoch {
        None => return Err(VerificationError::HeightOutOfRange),
        Some(epoch) if epoch != certificate_epoch => {
            return Err(VerificationError::EpochMismatch(epoch));
        }
        _ => {}
    }
    match verify() {
        Ok(()) => Ok(()),
        Err(error) => Err(VerificationError::Authentication(error)),
    }
}

/// The scope introduced by a decoded outcome at the expected boundary epoch.
pub(crate) fn boundary_scope(expected_epoch: u64, outcome_epoch: u64) -> Option<u64> {
    if expected_epoch == outcome_epoch {
        Some(outcome_epoch)
    } else {
        None
    }
}

/// Only successfully registered scopes may take precedence over the network identity.
pub(crate) fn registered<K>(entry: Option<(K, bool)>) -> Option<K> {
    match entry {
        Some((key, false)) => Some(key),
        _ => None,
    }
}

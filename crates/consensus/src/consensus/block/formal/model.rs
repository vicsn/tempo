//! Inputs to the recovery identity claims.
//!
//! - Each `u64` labels a value by equality. The labels stand for execution blocks, execution
//!   hashes, wire payloads, or coding roots. No assumption links the equality of labels in two
//!   domains.
//! - A response that cannot be fully decoded, has the wrong configuration or context, or has
//!   an invalid execution body is outside this model. The received execution hash is the hash
//!   of the sealed execution block. The received root is the root of the exact received wire
//!   payload under the certified configuration.
//! - The whole-block path in pinned Commonware checks the execution hash. With an untrusted
//!   commitment it recomputes the wire root. With a certified commitment it reuses that root.
//!   "Root checked" records the former case. The model does not establish the integrity of shard
//!   decoding or certify any commitment itself.

pub(crate) struct Response {
    pub(crate) execution: u64,
    pub(crate) wire: u64,
}

/// The same deterministic operations apply to both responses. Neither is assumed injective.
pub(crate) trait Identity {
    fn digest(&self, execution: u64) -> u64;

    /// The root under the selected commitment's fixed coding configuration.
    fn root(&self, wire: u64) -> u64;
}

pub(crate) fn accepts_whole<T: Identity>(
    identity: &T,
    response: &Response,
    digest: u64,
    root: u64,
    root_checked: bool,
) -> bool {
    if identity.digest(response.execution) != digest {
        return false;
    }
    if root_checked {
        return identity.root(response.wire) == root;
    }
    true
}

/// Distinct valid execution blocks with the same execution hash.
pub(crate) fn execution_collision<T: Identity>(identity: &T, a: u64, b: u64) -> bool {
    a != b && identity.digest(a) == identity.digest(b)
}

/// Distinct exact payloads with the same root under one coding configuration.
pub(crate) fn wire_collision<T: Identity>(identity: &T, a: u64, b: u64) -> bool {
    a != b && identity.root(a) == identity.root(b)
}

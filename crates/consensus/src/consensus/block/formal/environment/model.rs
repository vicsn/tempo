//! Inputs to the recovery identity claims.
//!
//! - Each `u64` labels a value by equality. The labels stand for execution blocks, execution
//!   hashes, wire payloads, or coding roots. No assumption links the equality of labels in two
//!   domains.
//! - Exact decoding and valid execution bodies are inputs. The decoded configuration and
//!   context tag can independently differ from those in the expected commitment. The received execution hash is the hash
//!   of the sealed execution block. The received root is the root of the exact received wire
//!   payload under the certified configuration.
//! - The whole-block path in pinned Commonware checks the execution hash. With an untrusted
//!   commitment it recomputes the wire root. With a certified commitment it reuses that root.
//!   "Root checked" records the former case. The model does not establish the integrity of shard
//!   decoding or certify any commitment itself.

use super::commonware::{ExpectedCommitment, from_decoded};

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[derive(Clone, Copy)]
pub(crate) struct Response {
    pub(crate) execution: u64,
    pub(crate) wire: u64,
    pub(crate) context: u64,
    pub(crate) config: u64,
}

/// The same deterministic operations apply to both responses. Neither is assumed injective.
pub(crate) trait Identity {
    fn digest(&self, execution: u64) -> u64;

    /// The coding root of the exact candidate encoding under the selected configuration.
    fn root(&self, config: u64, wire: u64) -> u64;
}

/// Apply the same admission check to either commitment mode.
pub(crate) fn accepts_whole<T: Identity>(
    identity: &T,
    response: &Response,
    expected: ExpectedCommitment,
) -> bool {
    matches!(
        from_decoded(identity, response, response.config, expected),
        Ok(())
    )
}

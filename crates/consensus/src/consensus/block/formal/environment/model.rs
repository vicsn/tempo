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

use super::commonware::{Annotation, Commitment, expected_commitment, from_decoded};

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

    /// The root under the selected commitment's fixed coding configuration.
    fn root(&self, wire: u64) -> u64;
}

/// A trusted annotation represents a local witness to the actor's existential
/// subscriber check. Untrusted represents the absence of such a witness.
pub(crate) fn accepts_whole<T: Identity>(
    identity: &T,
    response: &Response,
    commitment: Commitment,
    annotation: Annotation,
) -> bool {
    let expected = expected_commitment(annotation, commitment);
    matches!(
        from_decoded(identity, response, response.config, expected),
        Ok(())
    )
}

//! Inputs and environmental relations for the acknowledgement boundary.

#[path = "model/delivery.rs"]
pub(crate) mod delivery;

use crate::acknowledgement::{covers_prefix, lookup_limit};

/// A single attempt to release pending deliveries. The driver invokes this only when
/// the pending map and the lookup's pending entry exist and the storage read succeeded.
/// Digests are equality-preserving names for validated block hashes.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct Observation {
    pub lowest_pending: u64,
    pub highest_pending: u64,
    pub tracked_finalized: u64,
    pub persisted_height: u64,
    pub persisted_digest: u64,
    pub pending_digest: u64,
}

impl Observation {
    /// Models the actor's ordered drain at a queried pending height using the two
    /// production decisions. Marshal supplies a contiguous pending finalized chain.
    pub fn releases(&self, height: u64) -> bool {
        match lookup_limit(
            self.lowest_pending,
            self.highest_pending,
            self.tracked_finalized,
        ) {
            Some(limit) => {
                self.lowest_pending <= height
                    && height <= self.persisted_height
                    && covers_prefix(
                        limit,
                        self.persisted_height,
                        self.persisted_digest == self.pending_digest,
                    )
            }
            None => false,
        }
    }
}

/// The admission check for a delivery after VALID. At and below tracked finality,
/// the actor requires a canonical hash to exist and match the delivered hash.
pub fn admission(delivered: u64, tracked_finalized: u64, canonical_matches: bool) -> bool {
    !crate::acknowledgement::requires_canonical_match(delivered, tracked_finalized)
        || canonical_matches
}

/// Read the execution hash at a height on an authenticated descendant's
/// ancestry. A validated block hash binds a single path under collision resistance.
pub trait Chain {
    fn project(&self, payload: u64) -> u64;
    fn ancestor(&self, descendant: u64, height: u64) -> u64;
}

/// Each replica independently observes its pending range, a durable hash at
/// the requested height and a delivered proposal in its finalized ancestry.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct History {
    pub release: Observation,
    pub disk_hash: u64,
    pub finalized_payload: u64,
}

impl History {
    /// Storage and ordered delivery independently connect the durable and
    /// pending endpoints to this replica's finalized ancestry.
    pub fn consistent<T: Chain>(&self, chain: &T, height: u64) -> bool {
        self.disk_hash == chain.ancestor(self.release.persisted_digest, height)
            && chain.ancestor(self.release.pending_digest, height)
                == chain.ancestor(chain.project(self.finalized_payload), height)
    }
}

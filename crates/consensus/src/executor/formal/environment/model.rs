//! Inputs and environmental relations for the acknowledgement boundary.

#[path = "model/delivery.rs"]
pub(crate) mod delivery;
#[path = "model/output.rs"]
pub(crate) mod output;

use crate::acknowledgement::{drain_prefix, lookup_limit, release_endpoint};

/// The pending range and one successful storage response. The exact-height
/// pending entry may be absent. Digests preserve equality of validated hashes.
#[derive(Clone, Copy)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct Observation {
    pub lowest_pending: u64,
    pub highest_pending: u64,
    pub tracked_finalized: u64,
    pub persisted_height: u64,
    pub persisted_digest: u64,
    pub pending_digest: Option<u64>,
    pub query_pending: bool,
}

impl Observation {
    fn endpoint(&self) -> Option<u64> {
        let Some(limit) = lookup_limit(
            self.lowest_pending,
            self.highest_pending,
            self.tracked_finalized,
        ) else {
            return None;
        };
        release_endpoint(
            self.lowest_pending,
            limit,
            self.persisted_height,
            self.persisted_digest,
            self.pending_digest,
        )
    }

    /// Observes membership of the queried key in the released prefix.
    /// An ordered-map split keeps an existing key on exactly one side.
    pub fn releases(&self, height: u64) -> bool {
        let Some(endpoint) = self.endpoint() else {
            return false;
        };
        let pending = if self.query_pending
            && self.lowest_pending <= height
            && height <= self.highest_pending
        {
            Some(height)
        } else {
            None
        };
        let (released, _) = drain_prefix(
            pending,
            endpoint,
            |entry, split| match entry {
                Some(key) if key < split => (Some(key), None),
                _ => (None, entry),
            },
            None,
        );
        matches!(released, Some(_))
    }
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
        let Some(pending_digest) = self.release.pending_digest else {
            return false;
        };
        self.disk_hash == chain.ancestor(self.release.persisted_digest, height)
            && chain.ancestor(pending_digest, height)
                == chain.ancestor(chain.project(self.finalized_payload), height)
    }
}

/// One replica's response sequence and independent ancestry observations at
/// the queried height. Each retry supplies the pending range it saw.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct Responses {
    pub reads: Vec<Observation>,
    pub disk_hash: u64,
    pub finalized_payload: u64,
}

impl Responses {
    /// Selects the first attempt that releases the queried height.
    pub fn select_release(&self, height: u64) -> Option<History> {
        let reads: &[Observation] = &self.reads;
        let mut index = 0;
        while index < reads.len() {
            let release = reads[index];
            if release.releases(height) {
                return Some(History {
                    release,
                    disk_hash: self.disk_hash,
                    finalized_payload: self.finalized_payload,
                });
            }
            index += 1;
        }
        None
    }
}

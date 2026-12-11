//! Independent executor output observations and their release evidence.

use commonware_verification_simplex::formal::environment::model::history::Output;

use super::{Chain, Responses};

/// One recorded position in an executor's ordered acknowledgement log.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct AcknowledgedBlock {
    pub height: u64,
    pub released_at: u64,
    pub responses: Responses,
}

impl AcknowledgedBlock {
    /// Connect the independently recorded disk hash to this position's actual
    /// first release and to the payload of its authenticated consensus block.
    pub fn bound<T: Chain>(&self, chain: &T, height: u64, payload: u64, observed_at: u64) -> bool {
        if self.released_at > observed_at
            || self.height != height
            || self.responses.finalized_payload != payload
        {
            return false;
        }
        let Some(release) = self.responses.select_release(height) else {
            return false;
        };
        release.consistent(chain, height)
    }
}

/// Linearize the consensus chain after the common floor. A skipped consensus
/// view contributes no block or execution height. Every supplied log entry
/// requires its own first successful acknowledgement and ancestry evidence.
pub fn bound_log<T: Chain>(
    chain: &T,
    execution_floor: u64,
    observed_at: u64,
    log: &[AcknowledgedBlock],
    consensus: &[Output],
) -> bool {
    if log.len() != consensus.len() {
        return false;
    }
    let mut index = 0;
    let mut height = execution_floor;
    while index < log.len() {
        let Some(next) = height.checked_add(1) else {
            return false;
        };
        if !log[index].bound(chain, next, consensus[index].payload, observed_at) {
            return false;
        }
        height = next;
        index += 1;
    }
    true
}

/// Compare the observed block identities through the end of the shorter log.
/// Position zero follows the common execution floor on each replica.
pub fn prefix_comparable(left: &[AcknowledgedBlock], right: &[AcknowledgedBlock]) -> bool {
    let mut index = 0;
    while index < left.len() && index < right.len() {
        let a = &left[index];
        let b = &right[index];
        if a.height != b.height || a.responses.disk_hash != b.responses.disk_hash {
            return false;
        }
        index += 1;
    }
    true
}

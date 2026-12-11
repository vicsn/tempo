//! Owned inputs quantified over by the claims.

use crate::boundary::Boundary;

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct BoundaryAdmission {
    pub(crate) evidence: Boundary<u64, u64, u64>,
    pub(crate) height: u64,
    pub(crate) outgoing_epoch: Option<u64>,
    pub(crate) incoming_epoch: u64,
    pub(crate) floor_and_timestamp: (u64, u64),
}

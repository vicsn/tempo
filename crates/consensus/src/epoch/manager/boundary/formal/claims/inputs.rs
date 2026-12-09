//! Owned inputs quantified over by the claims.

use super::super::environment::model;

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct BoundaryAdmission {
    pub(crate) evidence: model::Evidence,
    pub(crate) height: u64,
    pub(crate) outgoing_epoch: Option<u64>,
    pub(crate) incoming_epoch: u64,
    pub(crate) floor_and_timestamp: (u64, u64),
}

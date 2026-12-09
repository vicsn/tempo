//! Owned inputs quantified over by the claims.

use super::super::environment::model;

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct DeliveredExecutionAgrees {
    pub(crate) a: model::Response,
    pub(crate) b: model::Response,
    pub(crate) digest: u64,
    pub(crate) root: u64,
    pub(crate) a_checked: bool,
    pub(crate) b_checked: bool,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct CheckedWireAgrees {
    pub(crate) a: model::Response,
    pub(crate) b: model::Response,
    pub(crate) digest: u64,
    pub(crate) root: u64,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct DecodedWireIsRetained {
    pub(crate) unread: usize,
    pub(crate) received: u64,
}

//! Owned inputs quantified over by the claims.

use super::super::environment::{
    commonware::{Annotation, Commitment},
    model,
};

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct DeliveredExecutionAgrees {
    pub(crate) a: model::Response,
    pub(crate) b: model::Response,
    pub(crate) commitment: Commitment,
    pub(crate) a_annotations: Vec<Annotation>,
    pub(crate) b_annotations: Vec<Annotation>,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct CheckedWireAgrees {
    pub(crate) a: model::Response,
    pub(crate) b: model::Response,
    pub(crate) commitment: Commitment,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct DecodedWireIsRetained {
    pub(crate) unread: usize,
    pub(crate) received: u64,
}

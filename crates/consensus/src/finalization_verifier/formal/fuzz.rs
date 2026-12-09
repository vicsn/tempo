//! Drive the same claim entry points on arbitrary owned inputs.

use super::claims::{self, inputs};

#[derive(arbitrary::Arbitrary)]
pub enum Claim {
    BindsFinality(inputs::BindsFinality),
    BindsBoundary(inputs::BindsBoundary),
    RetiresFallbacks(inputs::RetiresFallbacks),
    FinalityAfterBoundary(inputs::FinalityAfterBoundary),
}

impl Claim {
    /// Assert the selected claim against the verification environment.
    pub fn check(&self) {
        assert!(match self {
            Self::BindsFinality(input) => claims::binds_finality(input),
            Self::BindsBoundary(input) => claims::binds_boundary(input),
            Self::RetiresFallbacks(input) => claims::retires_fallbacks(input),
            Self::FinalityAfterBoundary(input) => claims::finality_after_boundary(input),
        });
    }
}

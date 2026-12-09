//! Drive the same claim entry points on arbitrary owned inputs.

use super::claims::{self, inputs};

#[derive(arbitrary::Arbitrary)]
pub enum Claim {
    BoundaryAdmission(inputs::BoundaryAdmission),
}

impl Claim {
    /// Assert the selected claim against the verification environment.
    pub fn check(&self) {
        assert!(match self {
            Self::BoundaryAdmission(input) => claims::boundary_admission(input),
        });
    }
}

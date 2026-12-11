//! Drive the same claim entry points on arbitrary owned inputs.

use super::claims::{self, inputs};
use super::environment::model;

#[derive(arbitrary::Arbitrary)]
pub enum Claim {
    DeliveredExecutionAgrees(inputs::DeliveredExecutionAgrees),
    CheckedWireAgrees(inputs::CheckedWireAgrees),
    DecodedWireIsRetained(inputs::DecodedWireIsRetained),
}

impl Claim {
    /// Assert the selected claim against the verification environment.
    pub fn check(&self) {
        assert!(match self {
            Self::DeliveredExecutionAgrees(input) =>
                claims::delivered_execution_agrees(&Environment, input),
            Self::CheckedWireAgrees(input) => claims::checked_wire_agrees(&Environment, input),
            Self::DecodedWireIsRetained(input) => claims::decoded_wire_is_retained(input),
        });
    }
}

struct Environment;

impl model::Identity for Environment {
    fn digest(&self, execution: u64) -> u64 {
        execution
    }

    fn root(&self, _config: u64, wire: u64) -> u64 {
        wire
    }
}

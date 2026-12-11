//! Authenticate independently observed consensus outputs against receipt rows.

use commonware_verification_simplex::formal::environment::model::history::{
    self, Observation, Round,
};

/// The Commonware committee and the consensus floor shared by both observers.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct Transcript {
    /// Validator count.
    pub committee: u32,
    /// View before the first receipt row.
    pub floor: u64,
    /// Payload at the common floor.
    pub payload: u64,
}

pub fn admitted(
    transcript: &Transcript,
    rows: &[Round],
    left: &Observation,
    right: &Observation,
) -> bool {
    history::outputs_admitted(
        transcript.committee,
        rows,
        transcript.floor,
        transcript.payload,
        left,
        right,
    )
}

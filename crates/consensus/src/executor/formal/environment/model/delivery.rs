//! Locate the paired delivery while replaying the authenticated Simplex evidence.

use commonware_verification_simplex::formal::environment::model::history::{self, Round};

/// The Commonware committee and its two causal histories from a shared floor.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct Transcript {
    /// Validator count.
    pub committee: u32,
    /// View before the first receipt row.
    pub floor: u64,
    /// Payload at the common floor.
    pub payload: u64,
    /// Index in the receipt rows that supplied the two pending ancestries.
    pub delivery: usize,
}

/// The two independently supplied payloads in the selected row, provided that
/// the row precedes or seals both histories and both histories later seal.
pub fn paired_delivery(transcript: &Transcript, rows: &[Round]) -> Option<(u64, u64)> {
    let Some((state, selected)) = history::evaluate_at(
        transcript.committee,
        rows,
        transcript.floor,
        transcript.payload,
        transcript.delivery,
    ) else {
        return None;
    };
    if state.left.sealed && state.right.sealed {
        selected
    } else {
        None
    }
}

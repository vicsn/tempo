//! Locate the paired delivery while replaying the authenticated Simplex evidence.

use commonware_verification_simplex::formal::environment::model::history::{
    self, Head, History, Round,
};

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
    let Some((state, selected)) = replay(transcript, rows) else {
        return None;
    };
    if state.left.sealed && state.right.sealed {
        selected
    } else {
        None
    }
}

fn select(
    row: &Round,
    state: &History,
    at_delivery: bool,
    selected: Option<(u64, u64)>,
) -> Option<(u64, u64)> {
    if at_delivery && !state.left.sealed && !state.right.sealed {
        if let (Some(left), Some(right)) = (row.left, row.right) {
            return Some((left.header.payload, right.header.payload));
        }
    }
    selected
}

fn replay(transcript: &Transcript, rows: &[Round]) -> Option<(History, Option<(u64, u64)>)> {
    let initial = Head {
        view: transcript.floor,
        payload: transcript.payload,
        available: 0,
        sealed: false,
        linked: true,
    };
    let mut state = History {
        left: initial,
        right: initial,
        equal: true,
    };
    let mut view = transcript.floor;
    let mut i = 0;
    let mut selected = None;
    while i < rows.len() {
        let Some(next_view) = view.checked_add(1) else {
            return None;
        };
        view = next_view;
        let row = &rows[i];
        selected = select(row, &state, i == transcript.delivery, selected);
        state = history::step(transcript.committee, view, state, row);
        i += 1;
    }
    Some((state, selected))
}

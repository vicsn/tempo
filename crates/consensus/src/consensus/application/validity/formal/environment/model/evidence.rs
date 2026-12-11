//! The relevant vote and evidence in each homogeneous epoch mode.

use super::{CallbackSubject, CheckedHeader, fresh_binding_matches};

#[derive(Clone, Copy)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub enum Mode {
    Inline,
    Deferred,
    Coded,
}

pub(crate) enum ApplicationVote {
    Notarize,
    Finalize,
}

#[derive(Clone, Copy)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct Checks {
    pub(crate) parent_matches: bool,
    pub(crate) context_matches: bool,
    pub(crate) header_passed: bool,
    pub(crate) execution_passed: bool,
    pub(crate) boundary_passed: bool,
}

#[derive(Clone, Copy)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub enum Evidence {
    Built(Checks),
    Verified(Checks),
    Optimistic,
    DurableOnly,
}

pub(crate) fn witness_vote(mode: Mode) -> ApplicationVote {
    match mode {
        Mode::Inline => ApplicationVote::Notarize,
        Mode::Deferred | Mode::Coded => ApplicationVote::Finalize,
    }
}

// The caller associates all observations with the same proposal. For a regular
// block, boundary_passed means no boundary comparison was applicable.
pub(crate) fn verified(checks: Checks) -> bool {
    if !fresh_binding_matches(checks.parent_matches, checks.context_matches)
        || !checks.header_passed
    {
        return false;
    }
    let header = CheckedHeader::new(Some(()));
    let execution = if checks.execution_passed {
        Some(())
    } else {
        None
    };
    match header.executed(execution) {
        Some((checked, ())) => checked.finish(Some(checks.boundary_passed)),
        None => false,
    }
}

pub(crate) fn honest_vote(mode: Mode, vote: ApplicationVote, evidence: Evidence) -> bool {
    match evidence {
        // A successful local build comes from the builder, which supplies its own
        // validity contract. Peer verification uses the shared completion path.
        Evidence::Built(checks) => {
            fresh_binding_matches(checks.parent_matches, checks.context_matches)
                && checks.header_passed
                && checks.execution_passed
                && checks.boundary_passed
        }
        Evidence::Verified(checks) => verified(checks),
        Evidence::Optimistic => match mode {
            Mode::Inline => false,
            Mode::Deferred | Mode::Coded => matches!(vote, ApplicationVote::Notarize),
        },
        Evidence::DurableOnly => match mode {
            Mode::Inline => matches!(vote, ApplicationVote::Finalize),
            Mode::Deferred | Mode::Coded => false,
        },
    }
}

pub type Subject = CallbackSubject<u64, u64>;

#[derive(Clone, Copy)]
/// Header and execution observations of the same proposed block. For a local
/// build, the builder and DKG actor supply the successful validity verdicts.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct Receipt {
    pub(crate) subject: Subject,
    pub(crate) evidence: Evidence,
}

/// The commitment of a semantic execution block in the selected epoch mode.
/// Full context/parent binding in coded mode is a separate claim.
pub(crate) trait Bind {
    fn commitment(&self, block: u64) -> u64;
}

#[cfg(test)]
#[path = "evidence/tests.rs"]
mod tests;

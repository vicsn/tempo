//! The relevant vote and evidence in each homogeneous epoch mode.

use super::{CheckedHeader, fresh_binding_matches};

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
pub(crate) fn checks_passed(checks: Checks) -> bool {
    if !fresh_binding_matches(checks.parent_matches, checks.context_matches)
        || !checks.header_passed
    {
        return false;
    }
    let header = CheckedHeader::new(checks.boundary_passed);
    let execution = if checks.execution_passed {
        Some(())
    } else {
        None
    };
    matches!(header.executed(execution), Some((true, ())))
}

pub(crate) fn honest_vote(mode: Mode, vote: ApplicationVote, evidence: Evidence) -> bool {
    match evidence {
        Evidence::Built(checks) | Evidence::Verified(checks) => checks_passed(checks),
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

#[derive(Clone, Copy)]
/// An authenticated fresh proposal. Identities are equality-preserving names.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct Subject {
    pub(crate) block: u64,
    pub(crate) parent: u64,
    pub(crate) context: u64,
}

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

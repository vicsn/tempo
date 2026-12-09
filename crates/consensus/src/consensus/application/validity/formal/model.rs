//! The relevant vote and evidence in each homogeneous epoch mode.

use super::super::validity::{CheckedHeader, fresh_binding_matches};

#[derive(Clone, Copy)]
pub(crate) enum Mode {
    Inline,
    Deferred,
    Coded,
}

pub(crate) enum ApplicationVote {
    Notarize,
    Finalize,
}

#[derive(Clone, Copy)]
pub(crate) struct Checks {
    pub(crate) parent_matches: bool,
    pub(crate) context_matches: bool,
    pub(crate) header_passed: bool,
    pub(crate) execution_passed: bool,
    pub(crate) boundary_passed: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum Evidence {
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

/// An authenticated fresh proposal. Identities are equality-preserving names.
pub(crate) struct Subject {
    pub(crate) block: u64,
    pub(crate) parent: u64,
    pub(crate) context: u64,
}

/// Header and execution observations of the same proposed block. For a local
/// build, the builder and DKG actor supply the successful validity verdicts.
pub(crate) struct Receipt {
    pub(crate) subject: Subject,
    pub(crate) evidence: Evidence,
}

/// The commitment of a semantic execution block in the selected epoch mode.
/// Full context/parent binding in coded mode is a separate claim.
pub(crate) trait Bind {
    fn commitment(&self, block: u64) -> u64;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_paths_cannot_witness_fresh_validity() {
        assert!(honest_vote(
            Mode::Inline,
            ApplicationVote::Finalize,
            Evidence::DurableOnly
        ));
        assert!(honest_vote(
            Mode::Deferred,
            ApplicationVote::Notarize,
            Evidence::Optimistic
        ));
        assert!(honest_vote(
            Mode::Coded,
            ApplicationVote::Notarize,
            Evidence::Optimistic
        ));
        assert!(!honest_vote(
            Mode::Inline,
            witness_vote(Mode::Inline),
            Evidence::DurableOnly
        ));
        assert!(!honest_vote(
            Mode::Deferred,
            witness_vote(Mode::Deferred),
            Evidence::Optimistic
        ));
        assert!(!honest_vote(
            Mode::Coded,
            witness_vote(Mode::Coded),
            Evidence::Optimistic
        ));
    }

    #[test]
    fn witness_requires_bound_build_or_verification() {
        let passed = || Checks {
            parent_matches: true,
            context_matches: true,
            header_passed: true,
            execution_passed: true,
            boundary_passed: true,
        };
        assert!(honest_vote(
            Mode::Inline,
            ApplicationVote::Notarize,
            Evidence::Built(passed())
        ));
        assert!(honest_vote(
            Mode::Deferred,
            ApplicationVote::Finalize,
            Evidence::Verified(passed())
        ));
        assert!(!honest_vote(
            Mode::Coded,
            ApplicationVote::Finalize,
            Evidence::Verified(Checks {
                execution_passed: false,
                ..passed()
            }),
        ));
        assert!(!honest_vote(
            Mode::Deferred,
            ApplicationVote::Finalize,
            Evidence::Verified(Checks {
                boundary_passed: false,
                ..passed()
            }),
        ));
        assert!(!honest_vote(
            Mode::Inline,
            ApplicationVote::Notarize,
            Evidence::Built(Checks {
                context_matches: false,
                ..passed()
            }),
        ));
    }
}

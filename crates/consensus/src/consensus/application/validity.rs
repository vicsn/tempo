//! Execution binding for fresh proposals in both the build and verification paths.

pub(super) fn fresh_binding_matches(parent_matches: bool, context_matches: bool) -> bool {
    parent_matches && context_matches
}

/// Identity carried with an application callback.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub(crate) struct CallbackSubject<TDigest, TContext> {
    /// Execution block submitted for verification.
    pub(crate) block: TDigest,
    /// Execution parent of that block.
    pub(crate) parent: TDigest,
    /// Full consensus context for the request.
    pub(crate) context: TContext,
}

impl<TDigest: PartialEq, TContext: PartialEq> CallbackSubject<TDigest, TContext> {
    /// Forwards a callback value only when it belongs to the expected subject.
    pub(crate) fn accept<T>(&self, expected: &Self, value: T) -> Option<T> {
        if self.block == expected.block
            && fresh_binding_matches(
                self.parent == expected.parent,
                self.context == expected.context,
            )
        {
            Some(value)
        } else {
            None
        }
    }
}

/// The header and the decoded boundary outcome belong to the proposal that
/// will be submitted to execution. Only a successful header check creates it.
pub(super) struct CheckedHeader<T>(T);

impl<T> CheckedHeader<T> {
    pub(super) fn new(value: T) -> Self {
        Self(value)
    }

    /// Preserve the header result only for a positive executor verdict.
    pub(super) fn executed<D>(self, verdict: Option<D>) -> Option<(T, D)> {
        match verdict {
            Some(duration) => Some((self.0, duration)),
            None => None,
        }
    }
}

#[cfg(test)]
#[path = "validity/formal/environment/model/evidence.rs"]
mod formal_evidence;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_witness_requires_every_observation() {
        use formal_evidence::{Checks, Evidence, Mode, honest_vote, witness_vote};

        for mode in [Mode::Inline, Mode::Deferred, Mode::Coded] {
            for flags in 0u8..32 {
                let checks = Checks {
                    parent_matches: flags & 1 != 0,
                    context_matches: flags & 2 != 0,
                    header_passed: flags & 4 != 0,
                    execution_passed: flags & 8 != 0,
                    boundary_passed: flags & 16 != 0,
                };
                for evidence in [Evidence::Built(checks), Evidence::Verified(checks)] {
                    assert_eq!(honest_vote(mode, witness_vote(mode), evidence), flags == 31);
                }
            }
        }
    }

    #[test]
    fn binding_requires_both_matches() {
        assert!(!fresh_binding_matches(false, false));
        assert!(!fresh_binding_matches(false, true));
        assert!(!fresh_binding_matches(true, false));
        assert!(fresh_binding_matches(true, true));
    }
}

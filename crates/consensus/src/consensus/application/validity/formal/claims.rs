//! Executable fresh validity claim for the selected honest witness.

use super::model::{Evidence, Mode, honest_vote, witness_vote};

pub(crate) fn fresh_witness_has_passed_all_checks(mode: Mode, evidence: Evidence) -> bool {
    if !honest_vote(mode, witness_vote(mode), evidence) {
        return true;
    }
    match evidence {
        Evidence::Built(checks) | Evidence::Verified(checks) => {
            checks.parent_matches
                && checks.context_matches
                && checks.header_passed
                && checks.execution_passed
                && checks.boundary_passed
        }
        Evidence::Optimistic | Evidence::DurableOnly => false,
    }
}

/// A quorum-authenticated fresh proposal and its honest witness have independent
/// subjects. An accepted witness establishes every applicable check on the
/// finalized execution block, unless the two block identities collide.
pub(crate) fn finalized_subject_is_valid<T: super::model::Bind>(
    bind: &T,
    mode: Mode,
    finalized: &super::model::Subject,
    receipt: &super::model::Receipt,
) -> bool {
    let observed = &receipt.subject;
    if !honest_vote(mode, witness_vote(mode), receipt.evidence)
        || observed.parent != finalized.parent
        || observed.context != finalized.context
        || bind.commitment(observed.block) != bind.commitment(finalized.block)
    {
        return true;
    }
    if observed.block != finalized.block {
        return bind.commitment(observed.block) == bind.commitment(finalized.block);
    }
    match receipt.evidence {
        Evidence::Built(c) | Evidence::Verified(c) => {
            c.parent_matches
                && c.context_matches
                && c.header_passed
                && c.execution_passed
                && c.boundary_passed
        }
        Evidence::Optimistic | Evidence::DurableOnly => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_witness_has_passed_all_checks_exhaustive() {
        use super::super::model::Checks;

        for mode in [Mode::Inline, Mode::Deferred, Mode::Coded] {
            assert!(fresh_witness_has_passed_all_checks(
                mode,
                Evidence::Optimistic
            ));
            assert!(fresh_witness_has_passed_all_checks(
                mode,
                Evidence::DurableOnly
            ));
            for flags in 0u8..32 {
                let checks = Checks {
                    parent_matches: flags & 1 != 0,
                    context_matches: flags & 2 != 0,
                    header_passed: flags & 4 != 0,
                    execution_passed: flags & 8 != 0,
                    boundary_passed: flags & 16 != 0,
                };
                assert!(fresh_witness_has_passed_all_checks(
                    mode,
                    Evidence::Built(checks)
                ));
                assert!(fresh_witness_has_passed_all_checks(
                    mode,
                    Evidence::Verified(checks)
                ));
            }
        }
    }
}

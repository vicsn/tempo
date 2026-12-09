//! Exercises the modeled evidence using the production validity decisions.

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

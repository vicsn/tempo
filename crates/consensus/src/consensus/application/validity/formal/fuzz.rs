//! Runs the claims with an equality-preserving symbolic commitment.

use super::{
    claims::{self, inputs},
    environment::model::Bind,
};

#[derive(arbitrary::Arbitrary)]
pub enum Claim {
    CallbackPreservesCheckedSubject(inputs::CallbackPreservesCheckedSubject),
    FreshWitnessHasPassedAllChecks(inputs::FreshWitnessHasPassedAllChecks),
    FinalizedSubjectIsValid(inputs::FinalizedSubjectIsValid),
    CertifiedApplicationWitness(inputs::CertifiedApplicationWitness),
}

struct Binding;

impl Bind for Binding {
    fn commitment(&self, block: u64) -> u64 {
        block
    }
}

pub fn check(claim: &Claim) -> bool {
    match claim {
        Claim::CallbackPreservesCheckedSubject(input) => {
            claims::callback_preserves_checked_subject(input)
        }
        Claim::FreshWitnessHasPassedAllChecks(input) => {
            claims::fresh_witness_has_passed_all_checks(input)
        }
        Claim::FinalizedSubjectIsValid(input) => {
            claims::finalized_subject_is_valid(&Binding, input)
        }
        Claim::CertifiedApplicationWitness(input) => {
            claims::certified_application_witness(&Binding, input)
        }
    }
}

//! Owned inputs to the verification claims.

use commonware_verification_simplex::formal::environment::model::quorum::Member;

use super::super::environment::model::{Evidence, Mode, Receipt, Subject, quorum::Round};

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct FreshWitnessHasPassedAllChecks {
    pub mode: Mode,
    pub evidence: Evidence,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct FinalizedSubjectIsValid {
    pub mode: Mode,
    pub finalized: Subject,
    pub receipt: Receipt,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct CertifiedApplicationWitness {
    pub round: Round,
    pub members: Vec<Member>,
    pub finalizers: Vec<bool>,
    pub receipts: Vec<Option<Receipt>>,
    pub n: u32,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct CallbackPreservesCheckedSubject {
    pub checked: crate::validity::CallbackSubject<u64, u64>,
    pub returned: crate::validity::CallbackSubject<u64, u64>,
    pub accepted: bool,
}

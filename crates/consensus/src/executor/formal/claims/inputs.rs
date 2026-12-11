//! Owned inputs to the verification claims.

use commonware_verification_simplex::formal::environment::model::history::Round;

use super::super::environment::model::{History, Observation, Responses, delivery::Transcript};

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct AcknowledgementIsCovered {
    pub observation: Observation,
    pub height: u64,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct RedeliveryRequiresCanonicalHash {
    pub delivered: u64,
    pub tracked_finalized: u64,
    pub delivered_digest: u64,
    pub canonical: Option<u64>,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct AcknowledgedPrefixAgreement {
    pub left: History,
    pub right: History,
    pub height: u64,
}

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub struct AuthenticatedAcknowledgementsAgree {
    pub left: Responses,
    pub right: Responses,
    pub height: u64,
    pub transcript: Transcript,
    pub rows: Vec<Round>,
}

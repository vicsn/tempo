//! Runs the claims with symbolic payload and ancestor identities.

use super::{
    claims::{self, inputs},
    environment::model::Chain,
};

#[derive(arbitrary::Arbitrary)]
pub enum Claim {
    AcknowledgementIsCovered(inputs::AcknowledgementIsCovered),
    RedeliveryRequiresCanonicalHash(inputs::RedeliveryRequiresCanonicalHash),
    AcknowledgedPrefixAgreement(inputs::AcknowledgedPrefixAgreement),
    AuthenticatedAcknowledgementsAgree(inputs::AuthenticatedAcknowledgementsAgree),
}

struct SymbolicChain;

impl Chain for SymbolicChain {
    fn project(&self, payload: u64) -> u64 {
        payload
    }

    fn ancestor(&self, descendant: u64, height: u64) -> u64 {
        descendant.wrapping_add(height)
    }
}

pub fn check(claim: &Claim) -> bool {
    match claim {
        Claim::AcknowledgementIsCovered(input) => claims::acknowledgement_is_covered(input),
        Claim::RedeliveryRequiresCanonicalHash(input) => {
            claims::redelivery_requires_canonical_hash(input)
        }
        Claim::AcknowledgedPrefixAgreement(input) => {
            claims::acknowledged_prefix_agreement(&SymbolicChain, input)
        }
        Claim::AuthenticatedAcknowledgementsAgree(input) => {
            claims::authenticated_acknowledgements_agree(&SymbolicChain, input)
        }
    }
}

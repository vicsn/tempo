//! Models only values supplied by the epoch actor's environment.

use super::super::super::boundary::Boundary;

/// A small identity model. Header and floor identities represent execution digests;
/// committees represent pairs of a public polynomial and its ordered participants.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[derive(Clone, Copy)]
pub struct Evidence {
    pub header_height: u64,
    pub finalized_height: u64,
    pub header_identity: u64,
    pub finalized_identity: u64,
    pub outcome_epoch: u64,
    pub certificate_epoch: Option<u64>,
    pub outcome_committee: u64,
    pub transition_committee: u64,
}

impl Evidence {
    pub(crate) fn observe(&self) -> Boundary {
        Boundary {
            header_height: self.header_height,
            finalized_height: self.finalized_height,
            outcome_epoch: self.outcome_epoch,
            certificate_epoch: self.certificate_epoch,
            digest_matches: self.header_identity == self.finalized_identity,
            committee_matches: self.outcome_committee == self.transition_committee,
        }
    }
}

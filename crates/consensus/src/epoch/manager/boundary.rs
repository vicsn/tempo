//! Consistency checks for a validator's incoming epoch boundary.

/// Fields observed independently from the boundary header, Marshal and DKG state.
pub(super) struct Boundary {
    /// Block number encoded in the selected header.
    pub(super) header_height: u64,
    /// Height returned by or indexed in Marshal's finalized archive.
    pub(super) finalized_height: u64,
    /// Epoch identified by the decoded outcome in the header.
    pub(super) outcome_epoch: u64,
    /// The outgoing epoch named by the coded finalization, if required by the floor.
    pub(super) certificate_epoch: Option<u64>,
    /// The header hash equals the execution digest committed by the selected floor.
    pub(super) digest_matches: bool,
    /// The DKG transition's public polynomial and participants equal the decoded outcome.
    pub(super) committee_matches: bool,
}

impl Boundary {
    /// Admits the floor and its timestamp unchanged when the evidence describes one epoch boundary.
    pub(super) fn bind_floor<T>(
        &self,
        height: u64,
        outgoing_epoch: Option<u64>,
        incoming_epoch: u64,
        floor: T,
    ) -> Option<T> {
        let consistent = self.header_height == height
            && self.finalized_height == height
            && self.outcome_epoch == incoming_epoch
            && self.digest_matches
            && self.committee_matches
            && match self.certificate_epoch {
                Some(epoch) => match outgoing_epoch {
                    Some(expected) => epoch == expected,
                    None => false,
                },
                None => true,
            };
        if consistent { Some(floor) } else { None }
    }
}

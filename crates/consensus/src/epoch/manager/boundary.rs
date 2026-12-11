//! Consistency checks for a validator's incoming epoch boundary.

/// Fields observed independently from the boundary header, Marshal and DKG state.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub(super) struct Boundary<D, P, M> {
    /// Block number encoded in the selected header.
    pub(super) header_height: u64,
    /// Height returned by or indexed in Marshal's finalized archive.
    pub(super) finalized_height: u64,
    /// Epoch identified by the decoded outcome in the header.
    pub(super) outcome_epoch: u64,
    /// The outgoing epoch named by the coded finalization, if required by the floor.
    pub(super) certificate_epoch: Option<u64>,
    /// Recomputed header hash.
    pub(super) header_identity: D,
    /// Execution digest committed by the selected floor.
    pub(super) finalized_identity: D,
    /// Public polynomial and ordered participants decoded from the header.
    pub(super) outcome_committee: (P, M),
    /// Public polynomial and ordered participants supplied by the DKG transition.
    pub(super) transition_committee: (P, M),
}

impl<D: PartialEq, P: PartialEq, M: PartialEq> Boundary<D, P, M> {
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
            && D::eq(&self.header_identity, &self.finalized_identity)
            && P::eq(&self.outcome_committee.0, &self.transition_committee.0)
            && M::eq(&self.outcome_committee.1, &self.transition_committee.1)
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

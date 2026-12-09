use super::super::super::supports_committee;

/// Inputs to the fresh-notarization count. Signers and their assigned committee
/// indices correspond one-to-one. Each counted signature is for the same proposal.
#[derive(Clone, Copy)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub(crate) struct Counts {
    pub(crate) participants: usize,
    pub(crate) signers: usize,
    pub(crate) byzantine_signers: usize,
    pub(crate) peer_shard_checks: usize,
    pub(crate) proposer_encoded: bool,
}

pub(crate) fn admissible(counts: &Counts) -> bool {
    let n = counts.participants;
    if !supports_committee(n) || counts.signers > n {
        return false;
    }
    let max_faults = (n - 1) / 3;
    if counts.signers < n - max_faults || counts.byzantine_signers > max_faults {
        return false;
    }
    let local = if counts.proposer_encoded { 1 } else { 0 };
    // The proposer may supply its own locally encoded shard. Every other honest
    // signer must have checked its own shard. These two sets of indices are disjoint.
    let honest = counts.signers - counts.byzantine_signers;
    counts.peer_shard_checks <= n - local && counts.peer_shard_checks + local >= honest
}

/// Certificate attribution supplies one independent slot per roster member.
/// The index in the authenticated committee is the assigned shard index.
#[derive(Clone, Copy)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub(crate) struct Member {
    pub(crate) voted_for: Option<u64>,
    pub(crate) byzantine: bool,
    pub(crate) checked: Option<(u64, usize)>,
    pub(crate) encoded: Option<u64>,
}

pub(crate) enum Evidence {
    Absent,
    Invalid,
    Byzantine,
    Checked,
    Encoded,
}

/// The fresh commitment is independent of the vote and of the local shard receipt.
pub(crate) fn evidence(
    member: &Member,
    index: usize,
    proposer: usize,
    commitment: u64,
) -> Evidence {
    if !matches!(member.voted_for, Some(vote) if vote == commitment) {
        return Evidence::Absent;
    }
    if member.byzantine {
        return Evidence::Byzantine;
    }
    if matches!(member.checked, Some((root, slot)) if root == commitment && slot == index) {
        return Evidence::Checked;
    }
    if index == proposer && matches!(member.encoded, Some(root) if root == commitment) {
        return Evidence::Encoded;
    }
    Evidence::Invalid
}

/// Aggregate observed votes in committee order. Each slot contributes once.
/// A signer without valid fresh evidence is outside the honest-voting contract.
pub(crate) fn collect(members: &[Member], proposer: usize, commitment: u64) -> Option<Counts> {
    if !supports_committee(members.len()) {
        return None;
    }
    let mut counts = Counts {
        participants: members.len(),
        signers: 0,
        byzantine_signers: 0,
        peer_shard_checks: 0,
        proposer_encoded: false,
    };
    let mut i = 0;
    while i < members.len() {
        let m = &members[i];
        match evidence(m, i, proposer, commitment) {
            Evidence::Absent => {}
            Evidence::Invalid => return None,
            Evidence::Byzantine => {
                counts.byzantine_signers = counts.byzantine_signers.saturating_add(1)
            }
            Evidence::Checked => {
                counts.peer_shard_checks = counts.peer_shard_checks.saturating_add(1)
            }
            Evidence::Encoded => counts.proposer_encoded = true,
        }
        i += 1;
    }
    counts.signers = counts
        .byzantine_signers
        .saturating_add(counts.peer_shard_checks)
        .saturating_add(usize::from(counts.proposer_encoded));
    Some(counts)
}

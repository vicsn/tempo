use super::assumptions::{Counts, admissible};

/// A fresh notarization has at least a decoding threshold of honest assigned
/// indices backed by peer shard checks or locally encoded proposer evidence,
/// including at least a threshold minus one backed by peer shard checks alone.
pub(crate) fn fresh_notarization_has_assigned_shard_evidence(counts: &Counts) -> bool {
    if !admissible(counts) {
        return true;
    }
    let min_shards = (counts.participants - 1) / 3 + 1;
    let local = if counts.proposer_encoded { 1 } else { 0 };
    counts.peer_shard_checks + local >= min_shards && counts.peer_shard_checks >= min_shards - 1
}

/// Each counted honest member has evidence for its own index and the same
/// fresh commitment. Only the designated proposer may substitute local encoding.
pub(crate) fn assigned_shard_matches_vote(
    member: &super::assumptions::Member,
    index: usize,
    proposer: usize,
    commitment: u64,
) -> bool {
    use super::assumptions::{Evidence, evidence};
    match evidence(member, index, proposer, commitment) {
        Evidence::Checked => {
            matches!(member.voted_for, Some(vote) if vote == commitment)
                && !member.byzantine
                && matches!(member.checked, Some((root, slot)) if root == commitment && slot == index)
        }
        Evidence::Encoded => {
            matches!(member.voted_for, Some(vote) if vote == commitment)
                && !member.byzantine
                && index == proposer
                && matches!(member.encoded, Some(root) if root == commitment)
        }
        _ => true,
    }
}

/// Count a quorum directly from its disjoint peer, proposer and Byzantine
/// slots. Subtract the non-peer slots from the quorum before comparing.
pub(crate) fn counted_quorum_has_shards(c: &Counts) -> bool {
    if !super::super::supports_committee(c.participants) {
        return true;
    }
    let f = (c.participants - 1) / 3;
    if c.byzantine_signers > f {
        return true;
    }
    let local = if c.proposer_encoded { 1 } else { 0 };
    let required_peers = c.participants - f - c.byzantine_signers - local;
    c.peer_shard_checks < required_peers
        || (c.peer_shard_checks >= f + 1 - local && c.peer_shard_checks >= f)
}

/// A quorum of individually admitted votes on one fresh commitment supplies
/// enough honest assigned indices. Each honest signer is assigned its position
/// in the roster, and the designated proposer may contribute locally.
pub(crate) fn authenticated_roster_has_shards(
    members: &[super::assumptions::Member],
    proposer: usize,
    commitment: u64,
) -> bool {
    match super::assumptions::collect(members, proposer, commitment) {
        None => true,
        Some(c) => counted_quorum_has_shards(&c),
    }
}

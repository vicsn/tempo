#[path = "claims/inputs.rs"]
pub(crate) mod inputs;

use super::environment::{
    commonware::{max_faults, minimum_shards, quorum},
    model::{self, admissible},
};

/// **An admissible count includes a decoding threshold of assigned indices.** (Safety.) An
/// admissible `counts` has at least a decoding threshold of peer and local evidence, and at
/// least threshold minus one peer checks. This accounts for the honest proposer without
/// counting its local encoding as a peer check.
/// Depends 92% on trusted code (statement 29%, assumptions 39%, plumbing 24%) of 38 lines.
pub(crate) fn fresh_notarization_has_assigned_shard_evidence(
    input: &inputs::FreshNotarizationHasAssignedShardEvidence,
) -> bool {
    let inputs::FreshNotarizationHasAssignedShardEvidence { counts, signers } = *input;
    if !admissible(&counts, signers) {
        return true;
    }
    let min_shards = minimum_shards(max_faults(counts.participants));
    let local = if counts.proposer_encoded { 1 } else { 0 };
    counts.peer_shard_checks + local >= min_shards && counts.peer_shard_checks >= min_shards - 1
}

/// **Each counted honest vote matches its assigned index and commitment.** (Safety.) A counted
/// peer check binds the member index and commitment, and local encoding is available only for
/// the designated proposer. The check excludes another slot or commitment from the count.
/// Depends 100% on trusted code (statement 20%, assumptions 36%, plumbing 44%) of 114 lines.
pub(crate) fn assigned_shard_matches_vote(input: &inputs::AssignedShardMatchesVote) -> bool {
    let inputs::AssignedShardMatchesVote {
        member,
        index,
        proposer,
        commitment,
    } = *input;
    use model::{Evidence, evidence};
    match evidence(&member, index, proposer, commitment) {
        Evidence::Checked => {
            matches!(member.voted_for, Some(vote) if vote == commitment)
                && !member.byzantine
                && matches!(member.received, Some(shard) if shard.commitment == commitment && shard.index == index && shard.passed)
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

/// **The disjoint counts of a fresh quorum reach the decoding threshold.** (Safety.) For a
/// supported committee and a bounded Byzantine count, enough counted peer slots to complete the
/// quorum imply a decoding threshold including any local slot and at least threshold minus one
/// peer checks.
/// Depends 89% on trusted code (statement 54%, assumptions 0%, plumbing 35%) of 26 lines.
pub(crate) fn counted_quorum_has_shards(input: &inputs::CountedQuorumHasShards) -> bool {
    let inputs::CountedQuorumHasShards { c } = *input;
    if !super::super::supports_committee(c.participants) {
        return true;
    }
    let f = max_faults(c.participants);
    if c.byzantine_signers > f {
        return true;
    }
    let local = if c.proposer_encoded { 1 } else { 0 };
    let required_peers = quorum(c.participants) - c.byzantine_signers - local;
    c.peer_shard_checks < required_peers
        || (c.peer_shard_checks >= minimum_shards(f) - local && c.peer_shard_checks >= f)
}

/// **An admissible fresh roster at quorum reaches the decoding threshold.** (Safety.) If
/// scanning the supplied roster succeeds and its votes reach quorum within the fault bound, the
/// roster provides enough honest assigned slots. Scanning indexes independently attributed
/// members and rejects unsupported honest votes.
/// Depends 98% on trusted code (statement 17%, assumptions 44%, plumbing 37%) of 158 lines.
pub(crate) fn authenticated_roster_has_shards(
    input: &inputs::AuthenticatedRosterHasShards,
) -> bool {
    let inputs::AuthenticatedRosterHasShards {
        ref members,
        proposer,
        commitment,
    } = *input;
    match model::collect(members, proposer, commitment) {
        None => true,
        Some(c) => counted_quorum_has_shards(&inputs::CountedQuorumHasShards { c }),
    }
}

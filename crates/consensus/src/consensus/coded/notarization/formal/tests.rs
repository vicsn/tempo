use super::{
    super::supports_committee,
    claims::{
        assigned_shard_matches_vote, authenticated_roster_has_shards, counted_quorum_has_shards,
        fresh_notarization_has_assigned_shard_evidence, inputs::*,
    },
    environment::model::{Counts, admissible},
};

#[test]
fn coded_committee_boundaries() {
    assert!(!supports_committee(3));
    assert!(supports_committee(4));
    assert!(supports_committee(49_153));
    assert!(!supports_committee(49_154));
}

#[test]
fn honest_peer_checks_exclude_the_locally_encoded_proposer() {
    let mut counts = Counts {
        participants: 4,
        signers: 3,
        byzantine_signers: 1,
        peer_shard_checks: 1,
        proposer_encoded: true,
    };
    assert!(admissible(&counts));
    assert!(fresh_notarization_has_assigned_shard_evidence(
        &FreshNotarizationHasAssignedShardEvidence { counts }
    ));
    counts.proposer_encoded = false;
    assert!(!admissible(&counts));
    counts.peer_shard_checks += 1;
    assert!(admissible(&counts));
    assert!(fresh_notarization_has_assigned_shard_evidence(
        &FreshNotarizationHasAssignedShardEvidence { counts }
    ));
}

#[test]
fn partial_votes_are_not_a_notarization() {
    let counts = Counts {
        participants: 4,
        signers: 2,
        byzantine_signers: 1,
        peer_shard_checks: 1,
        proposer_encoded: false,
    };
    assert!(!admissible(&counts));
}

#[test]
fn counts_distinct_authenticated_slots_for_the_same_commitment() {
    use super::environment::model::{Member, ShardCheck, collect};
    let members = |last: (u64, usize, bool)| {
        [
            Member {
                voted_for: Some(3),
                byzantine: true,
                received: None,
                encoded: None,
            },
            Member {
                voted_for: Some(3),
                byzantine: false,
                received: None,
                encoded: Some(3),
            },
            Member {
                voted_for: None,
                byzantine: false,
                received: None,
                encoded: None,
            },
            Member {
                voted_for: Some(3),
                byzantine: false,
                received: Some(ShardCheck {
                    commitment: last.0,
                    index: last.1,
                    passed: last.2,
                }),
                encoded: None,
            },
        ]
    };
    let valid = members((3, 3, true));
    let counts = collect(&valid, 1, 3).unwrap();
    assert!(authenticated_roster_has_shards(
        &AuthenticatedRosterHasShards {
            members: valid.to_vec(),
            proposer: 1,
            commitment: 3
        }
    ));
    assert!(counted_quorum_has_shards(&CountedQuorumHasShards {
        c: counts
    }));
    for (index, member) in valid.iter().enumerate() {
        assert!(assigned_shard_matches_vote(&AssignedShardMatchesVote {
            member: *member,
            index,
            proposer: 1,
            commitment: 3
        }));
    }
    assert!(admissible(&counts));
    assert_eq!(counts.peer_shard_checks, 1);
    assert!(counts.proposer_encoded);
    assert!(collect(&members((3, 2, true)), 1, 3).is_none());
    assert!(collect(&members((4, 3, true)), 1, 3).is_none());
    assert!(collect(&members((3, 3, true)), 2, 3).is_none());
    assert!(collect(&members((3, 3, false)), 1, 3).is_none());
}

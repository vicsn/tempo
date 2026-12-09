use super::{
    claims::{self, inputs},
    environment::model::{Commitment, Context, ContextHash, Quorum, Reconstruction},
};

struct ContextTag;

impl ContextHash for ContextTag {
    fn hash(&self, context: &Context) -> u64 {
        context.slot
    }
}

#[test]
fn fallback_checks_the_selected_parent_or_reports_a_collision() {
    let commitment = || Commitment {
        block: 3,
        root: 5,
        context: 7,
        config: 11,
    };
    let parent = || Context {
        slot: 7,
        parent: (13, commitment()),
    };
    let mut input = inputs::FreshFinalityBindsParent {
        advertised: commitment(),
        candidate: Reconstruction {
            commitment: commitment(),
            context: parent(),
            execution_parent: 3,
            fetched_parent: commitment(),
        },
        selected: parent(),
        uses_embedded_context: true,
        quorum: Quorum {
            notarize: 3,
            finalize: 3,
            fault_bound: 1,
        },
    };
    assert!(claims::fresh_finality_binds_parent(&ContextTag, &input));
    input.selected.parent.0 += 1;
    assert!(claims::fresh_finality_binds_parent(&ContextTag, &input));
}

#[test]
fn parent_checks_bind_every_commitment_field() {
    let commitment = || Commitment {
        block: 3,
        root: 5,
        context: 7,
        config: 11,
    };
    assert!(claims::decoded_parent_digest_matches(
        &inputs::DecodedParentDigestMatches {
            execution_parent: 5,
            committed_block: 3,
        }
    ));
    let mut input = inputs::AcceptedParentIsSelected {
        embedded: (13, commitment()),
        selected: (13, commitment()),
        execution_parent: 3,
    };
    assert!(claims::accepted_parent_is_selected(&input));
    input.embedded.1.root += 1;
    assert!(claims::accepted_parent_is_selected(&input));
    assert!(claims::quorums_include_honest_votes(
        &inputs::QuorumsIncludeHonestVotes {
            quorum: Quorum {
                notarize: 3,
                finalize: 3,
                fault_bound: 1,
            },
            notarize_byzantine: 1,
            finalize_byzantine: 0,
        }
    ));
}

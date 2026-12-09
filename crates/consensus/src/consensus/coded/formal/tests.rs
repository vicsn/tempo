use super::{
    claims::{self, inputs},
    environment::{
        commonware::{
            is_inferred_reproposal_at_certify, is_valid_reproposal_at_verify, verify_proposal,
        },
        harness::application_accepts,
        model::{Commitment, Context, ContextHash, Quorum, Reconstruction},
    },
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
        epoch: 0,
        parent: (13, commitment()),
    };
    let mut input = inputs::FreshFinalityBindsParent {
        advertised: Commitment {
            block: 17,
            ..commitment()
        },
        active_config: 11,
        candidate: Reconstruction {
            commitment: Commitment {
                block: 17,
                ..commitment()
            },
            context: parent(),
            execution_parent: 3,
            height: 3,
            parent_height: 2,
            mapped_epoch: Some(0),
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
    assert!(matches!(
        verify_proposal(
            &input.advertised,
            &input.selected.parent.1,
            input.active_config,
            7
        ),
        Ok(false),
    ));
    assert!(application_accepts(
        &input.candidate,
        &input.selected,
        &input.advertised,
        7
    ));
    assert!(claims::fresh_finality_binds_parent(&ContextTag, &input));
    input.selected.parent.0 += 1;
    assert!(!application_accepts(
        &input.candidate,
        &input.selected,
        &input.advertised,
        7
    ));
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

#[test]
fn reproposal_ignores_the_fresh_tag_and_requires_the_boundary() {
    let parent = Commitment {
        block: 3,
        root: 5,
        context: 7,
        config: 11,
    };
    assert!(matches!(verify_proposal(&parent, &parent, 11, 0), Ok(true)));
    assert!(verify_proposal(&parent, &parent, 12, 0).is_err());
    assert!(!is_valid_reproposal_at_verify(4, Some(5)));
    assert!(is_valid_reproposal_at_verify(5, Some(5)));
    assert!(is_inferred_reproposal_at_certify(5, Some(5), 0, 7, 0, 8));
    assert!(!is_inferred_reproposal_at_certify(5, Some(5), 0, 7, 1, 8));
    assert!(!is_inferred_reproposal_at_certify(5, Some(5), 0, 7, 0, 7));
}

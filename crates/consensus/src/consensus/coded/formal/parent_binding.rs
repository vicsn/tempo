//! Claims for the coded candidate's parent binding.
//!
//! The received candidate contributes its parent view, full coding commitment and execution
//! parent digest. Consensus contributes a separate parent view and full coding commitment.
//! Neither input is derived from the other in these claims. The model represents a commitment
//! by its four fields and imposes no collision-resistance assumption at this boundary.
//!
//! In production the views and digests use value equality, and Commonware's
//! `Commitment::eq` compares block digest, shard root, context digest and coding config.
//! The received commitment's block digest is a field projection, as in the model.
//!
//! The application gets the selected context from Commonware. The finality model is for a fresh
//! vote and abstracts the driver boundary as follows:
//!
//! - `Marshaled::verify` checks the independently advertised commitment against a voter's
//!   selected context hash, active coding config, and assigned shard. For this claim we need
//!   only the context hash equality. A threshold-authenticated notarization has distinct
//!   roster members and contains an honest context-checking vote when its threshold exceeds
//!   the Byzantine fault bound. The selected context here is the context used by that honest
//!   notarizer. A local leader vote may bind the tag when encoding its own proposal. This
//!   identifies what the finalized commitment extends, conditional on the selected context
//!   having the expected consensus ancestry.
//! - A fresh finalization references the same (round, commitment) as that notarization. An
//!   honest successful certification receives a reconstructed candidate. Commonware's
//!   `validate_block` checks the exact reconstructed commitment and the embedded context hash.
//! - The deferred local gate verifies against the selected context. If it was unavailable,
//!   `certify_from_embedded_context` verifies against the candidate's embedded context instead.
//!   Both call the production application parent check after exact parent retrieval. The
//!   selected context used at the honest notarization anchors the fallback even if that signer
//!   loses its local gate.
//!
//! The hash is arbitrary. A collision between the honest voter's selected context and the
//! reconstructed candidate's embedded context is reported explicitly. This claim depends
//! on the authenticated quorum and the Commonware call-site assumptions above. It does not
//! model shard recovery, codec injection, the runtime, or boundary re-proposals.

#![allow(dead_code, reason = "verification extracts the claims directly")]

#[path = "../parent_binding.rs"]
mod parent_binding;

use parent_binding::{execution_parent_matches, parent_matches};

/// Models independent decoded inputs with arbitrary tokens for digests and coding config.
pub(crate) mod model {
    #[derive(PartialEq)]
    pub(crate) struct Commitment {
        pub(crate) block: u64,
        pub(crate) root: u64,
        pub(crate) context: u64,
        pub(crate) config: u64,
    }

    pub(crate) type Parent = (u64, Commitment);

    /// Opaque leader and round identity, with the selected or embedded parent.
    pub(crate) struct Context {
        pub(crate) slot: u64,
        pub(crate) parent: Parent,
    }

    pub(crate) trait ContextHash {
        fn hash(&self, context: &Context) -> u64;
    }

    /// The independently received reconstruction and its calculated commitment.
    pub(crate) struct Reconstruction {
        pub(crate) commitment: Commitment,
        pub(crate) context: Context,
        pub(crate) execution_parent: u64,
        /// The returned parent block's commitment from a separate marshal fetch.
        pub(crate) fetched_parent: Commitment,
    }

    /// Lower bounds on distinct authenticated votes for the same epoch roster and proposal key.
    /// The safety condition is that both bounds exceed the maximum Byzantine participation.
    pub(crate) struct Quorum {
        pub(crate) notarize: u16,
        pub(crate) finalize: u16,
        pub(crate) fault_bound: u16,
    }
}

/// Commonware checks the exact fetched parent before passing the candidate to the application.
fn application_accepts(candidate: &model::Reconstruction, parent: &model::Parent) -> bool {
    candidate.fetched_parent.eq(&parent.1)
        && parent_matches(
            &candidate.context.parent,
            parent,
            &candidate.execution_parent,
            &candidate.context.parent.1.block,
        )
}

/// The finality conclusion, defined independently of the production parent predicate.
fn binds_or_collides(
    candidate: &model::Reconstruction,
    selected: &model::Context,
    embedded_tag: u64,
    selected_tag: u64,
) -> bool {
    let embedded = &candidate.context.parent;
    let selected = &selected.parent;
    let same_parent = embedded.0 == selected.0 && embedded.1.eq(&selected.1);
    (same_parent
        && candidate.fetched_parent.eq(&selected.1)
        && candidate.execution_parent == selected.1.block)
        || (!same_parent && embedded_tag == selected_tag)
}

pub(crate) mod claims {
    use super::{
        application_accepts, binds_or_collides, execution_parent_matches, model, parent_matches,
    };

    /// Decoding enforces the execution digest link on independently chosen digests.
    pub(crate) fn decoded_parent_digest_matches(
        execution_parent: u64,
        committed_block: u64,
    ) -> bool {
        execution_parent_matches(&execution_parent, &committed_block)
            == (execution_parent == committed_block)
    }

    /// Application acceptance requires agreement on the selected view, every selected
    /// commitment field, and the execution digest named by that commitment.
    pub(crate) fn accepted_parent_is_selected(
        embedded: model::Parent,
        selected: model::Parent,
        execution_parent: u64,
    ) -> bool {
        !parent_matches(&embedded, &selected, &execution_parent, &embedded.1.block)
            || (embedded.0 == selected.0
                && embedded.1.block == selected.1.block
                && embedded.1.root == selected.1.root
                && embedded.1.context == selected.1.context
                && embedded.1.config == selected.1.config
                && execution_parent == selected.1.block)
    }

    /// Each authenticated quorum contains an honest vote when its threshold exceeds the
    /// fault bound. The supplied Byzantine vote counts are independent for the two quorums.
    pub(crate) fn quorums_include_honest_votes(
        quorum: model::Quorum,
        notarize_byzantine: u16,
        finalize_byzantine: u16,
    ) -> bool {
        if quorum.notarize <= quorum.fault_bound
            || quorum.finalize <= quorum.fault_bound
            || notarize_byzantine > quorum.fault_bound
            || finalize_byzantine > quorum.fault_bound
        {
            return true;
        }
        notarize_byzantine < quorum.notarize && finalize_byzantine < quorum.finalize
    }

    /// Even with independent advertisement and reconstruction, fresh finality certifies the
    /// selected parent and its execution digest, or exhibits a context hash collision.
    pub(crate) fn fresh_finality_binds_parent<THash: model::ContextHash>(
        hash: &THash,
        advertised: &model::Commitment,
        candidate: &model::Reconstruction,
        selected: &model::Context,
        uses_embedded_context: bool,
        quorum: model::Quorum,
    ) -> bool {
        // A matching notarization and finalization with these thresholds each has an honest
        // witness. The independent certificate, roster and honest-behavior assumptions are above.
        if quorum.notarize <= quorum.fault_bound || quorum.finalize <= quorum.fault_bound {
            return true;
        }
        let selected_tag = hash.hash(selected);
        let embedded_tag = hash.hash(&candidate.context);
        if selected_tag != advertised.context
            || !candidate.commitment.eq(advertised)
            || embedded_tag != candidate.commitment.context
        {
            return true;
        }

        let embedded = &candidate.context.parent;
        let local_accepted = application_accepts(candidate, &selected.parent);
        let embedded_accepted = application_accepts(candidate, embedded);
        if (uses_embedded_context && !embedded_accepted)
            || (!uses_embedded_context && !local_accepted)
        {
            return true;
        }

        binds_or_collides(candidate, selected, embedded_tag, selected_tag)
    }
}

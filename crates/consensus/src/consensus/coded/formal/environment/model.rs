//! Claims for the coded candidate's parent binding.
//!
//! The received candidate contributes its parent view, full coding commitment and execution
//! parent digest. Consensus contributes a separate parent view and full coding commitment.
//! Neither input is derived from the other in these claims. The model represents a commitment
//! by its four fields and imposes no collision-resistance assumption at this boundary.
//!
//! Views, digests and configurations are equality labels. The model represents
//! Commonware's canonical packed commitment by its four typed fields. Equality
//! of these labels represents byte equality on valid commitments.
//!
//! The application gets the selected context from Commonware. The finality model is for a fresh
//! vote and abstracts the driver boundary as follows:
//!
//! - `Marshaled::verify` checks the independently advertised commitment against a voter's
//!   selected context hash, active coding config, and assigned shard. The source projection
//!   checks the actual fresh proposal branch before considering finality. A threshold-authenticated
//!   notarization has distinct roster members and contains an honest context-checking vote when its threshold exceeds
//!   the Byzantine fault bound. The selected context here is the context used by that honest
//!   notarizer. A local leader vote may bind the tag when encoding its own proposal. This
//!   identifies what the finalized commitment extends, conditional on the selected context
//!   having the expected consensus ancestry.
//! - A fresh finalization references the same (round, commitment) as that notarization. An
//!   honest successful certification receives a reconstructed candidate. Commonware's
//!   `validate_block` checks the exact reconstructed commitment, fetched parent and the embedded
//!   context before invoking the application.
//! - The deferred local gate verifies against the selected context. If it was unavailable,
//!   `certify_from_embedded_context` verifies against the candidate's embedded context instead.
//!   Both call the production application parent check after exact parent retrieval. The
//!   selected context used at the honest notarization anchors the fallback even if that signer
//!   loses its local gate.
//!
//! The hash is arbitrary. A collision between the honest voter's selected context and the
//! reconstructed candidate's embedded context is reported explicitly. This claim depends
//! on the authenticated quorum and the Commonware call-site assumptions above. It does not
//! model shard recovery, codec injection, or the runtime. The separate routing claim covers
//! verify-time eligibility and certify-time inference for boundary re-proposals.

#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub(crate) struct Commitment {
    pub(crate) block: u64,
    pub(crate) root: u64,
    pub(crate) context: u64,
    pub(crate) config: u64,
}

impl PartialEq for Commitment {
    fn eq(&self, other: &Self) -> bool {
        self.block == other.block
            && self.root == other.root
            && self.context == other.context
            && self.config == other.config
    }
}

impl Commitment {
    pub(crate) fn config(&self) -> u64 {
        self.config
    }

    pub(crate) fn context(&self) -> u64 {
        self.context
    }
}

pub(crate) type Parent = (u64, Commitment);

/// Opaque leader and round identity, with the selected or embedded parent.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub(crate) struct Context {
    pub(crate) slot: u64,
    pub(crate) epoch: u64,
    pub(crate) parent: Parent,
}

impl PartialEq for Context {
    fn eq(&self, other: &Self) -> bool {
        self.slot == other.slot
            && self.epoch == other.epoch
            && self.parent.0 == other.parent.0
            && self.parent.1.eq(&other.parent.1)
    }
}

pub(crate) trait ContextHash {
    fn hash(&self, context: &Context) -> u64;
}

/// The independently received reconstruction and its calculated commitment.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub(crate) struct Reconstruction {
    pub(crate) commitment: Commitment,
    pub(crate) context: Context,
    pub(crate) execution_parent: u64,
    pub(crate) height: u64,
    pub(crate) parent_height: u64,
    pub(crate) mapped_epoch: Option<u64>,
    /// The returned parent block's commitment from a separate marshal fetch.
    pub(crate) fetched_parent: Commitment,
}

/// Lower bounds on distinct authenticated votes for the same epoch roster and proposal key.
/// The safety condition is that both bounds exceed the maximum Byzantine participation.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub(crate) struct Quorum {
    pub(crate) notarize: u16,
    pub(crate) finalize: u16,
    pub(crate) fault_bound: u16,
}

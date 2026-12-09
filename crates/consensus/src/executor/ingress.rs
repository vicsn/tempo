use commonware_actor::Feedback;
use commonware_consensus::{
    Reporter,
    marshal::Update,
    simplex::types::Context,
    types::{Round, View},
};
use commonware_cryptography::{Digested, Digestible as _, ed25519::PublicKey};
use eyre::{OptionExt as _, WrapErr as _, ensure};
use futures::{
    channel::{mpsc, oneshot},
    future::BoxFuture,
};
use std::{sync::Arc, time::Duration};
use tempo_dkg_onchain_artifacts::CeremonyOutput;
use tempo_payload_types::{TempoBuiltPayload, TempoPayloadAttributes};
use tracing::Span;

use crate::consensus::{Digest, application::validity::CallbackSubject, block::Block};

type VerificationSubject = CallbackSubject<Digest, Context<Digest, PublicKey>>;

#[derive(Clone, Debug)]
pub(crate) struct Mailbox {
    pub(super) inner: mpsc::UnboundedSender<Message>,
}

impl Mailbox {
    /// Records consensus's parent before application validation or proposal
    /// preparation can fail, so the executor can still converge onto it.
    pub(crate) fn report_pending_head(
        &self,
        round: Round,
        parent: (View, Digest),
    ) -> eyre::Result<()> {
        self.inner
            .unbounded_send(Message::in_current_span(Command::PendingHead {
                round,
                parent,
            }))
            .wrap_err("failed reporting consensus parent to executor, this means it exited")
    }

    /// Verifies `block` against the execution layer, fetching missing ancestors
    /// as needed. The newest context's parent selects the pending head.
    ///
    /// Returns the time spent in engine calls for a valid block, `None` for an
    /// invalid block, or an error if verification could not complete for this request.
    pub(crate) async fn verify_block(
        &self,
        context: Context<Digest, PublicKey>,
        block: Digested<Block>,
    ) -> eyre::Result<Option<Duration>> {
        let expected = VerificationSubject {
            block: block.digest(),
            parent: context.parent.1,
            context: context.clone(),
        };
        let (response, rx) = oneshot::channel();
        self.inner
            .unbounded_send(Message::in_current_span(VerifyBlock {
                context,
                block,
                response,
            }))
            .wrap_err("failed sending validate-block request to agent, this means it exited")?;
        let receipt = rx.await.wrap_err(
            "executor dropped the validation response channel: the request was \
            stale, validation failed, or the executor shut down",
        )?;
        receipt.subject.accept(&expected, receipt.verdict).ok_or_eyre(
            "executor returned a verification callback for a different proposal, parent or context",
        )
    }

    /// Requests the executor to build a proposal on top of `context`'s parent.
    ///
    /// The parent in the newest request context selects the pending head,
    /// independently of whether the request completes or is canceled.
    ///
    /// Pass a fresh allocation of the context for each request. The returned
    /// channel carries that allocation with the completed payload. Dropping
    /// the receiver tells the executor to drop the payload job.
    ///
    /// Conversely, the executor dropping its sender means the build failed;
    /// the executor logs the cause.
    ///
    /// Fetches and delivers the parent, then starts the build if it is VALID.
    /// If `deferred_ceremony_output` is set, the executor resolves it after the
    /// VALID answer and puts the result into `attributes`.
    /// A newer request can replace a queued build. Once started, the build
    /// continues until it finishes, fails, or its receiver is dropped.
    pub(crate) fn build_proposal(
        &self,
        context: Arc<Context<Digest, PublicKey>>,
        attributes: TempoPayloadAttributes,
        deferred_ceremony_output: Option<DeferredCeremonyOutput>,
    ) -> eyre::Result<oneshot::Receiver<BuiltProposal>> {
        let (response, rx) = oneshot::channel();
        self.inner
            .unbounded_send(Message::in_current_span(Build {
                context,
                attributes: Box::new(attributes),
                deferred_ceremony_output,
                response,
            }))
            .wrap_err(
                "failed sending canonicalize and build request to agent, this means it exited",
            )?;
        Ok(rx)
    }
}

#[derive(Debug)]
pub(super) struct Message {
    pub(super) cause: Span,
    pub(super) command: Command,
}

impl Message {
    fn in_current_span(command: impl Into<Command>) -> Self {
        Self {
            cause: Span::current(),
            command: command.into(),
        }
    }
}

#[derive(Debug)]
pub(super) enum Command {
    /// Reports consensus's parent independently of a build or verification.
    PendingHead {
        round: Round,
        parent: (View, Digest),
    },
    /// Requests the agent to canonicalize the head and build a new payload.
    Build(Box<Build>),
    /// Requests the agent to verify a block against the execution layer.
    VerifyBlock(Box<VerifyBlock>),
    /// Requests the agent to forward a finalization event to the execution layer.
    Finalize(Box<Update<Block>>),
}

#[derive(Debug)]
pub(super) struct Build {
    pub(super) context: Arc<Context<Digest, PublicKey>>,
    pub(super) attributes: Box<TempoPayloadAttributes>,
    /// Set for a boundary proposal, which carries the DKG ceremony output.
    pub(super) deferred_ceremony_output: Option<DeferredCeremonyOutput>,
    pub(super) response: oneshot::Sender<BuiltProposal>,
}

/// Payload resolved by the executor for a particular proposal build.
#[derive(Debug)]
pub(crate) struct BuiltProposal {
    /// Allocation shared with the single originating request.
    pub(super) context: Arc<Context<Digest, PublicKey>>,
    /// Payload returned by the builder for the job's payload ID.
    pub(super) payload: TempoBuiltPayload,
}

impl BuiltProposal {
    /// Returns the payload only to the matching build request.
    pub(crate) fn into_payload(
        self,
        expected_context: &Arc<Context<Digest, PublicKey>>,
    ) -> eyre::Result<TempoBuiltPayload> {
        ensure!(
            Arc::ptr_eq(&self.context, expected_context),
            "executor returned a payload callback for a different build request"
        );
        Ok(self.payload)
    }
}

/// The DKG ceremony output of a boundary proposal, which consensus produces
/// while the executor delivers the parent.
///
/// The executor resolves it once, after the engine returned VALID for the
/// parent, puts it into the payload attributes and waits for it before the
/// forkchoice update that starts the build. The build holds the execution slot
/// while it waits.
///
/// It must be `Sync` because it travels in the executor's mailbox messages.
pub(crate) struct DeferredCeremonyOutput(
    Box<
        dyn FnOnce(Digested<Block>) -> BoxFuture<'static, eyre::Result<CeremonyOutput>>
            + Send
            + Sync,
    >,
);

impl DeferredCeremonyOutput {
    pub(crate) fn new<F>(make: F) -> Self
    where
        F: FnOnce(Digested<Block>) -> BoxFuture<'static, eyre::Result<CeremonyOutput>>
            + Send
            + Sync
            + 'static,
    {
        Self(Box::new(make))
    }

    pub(super) fn resolve(
        self,
        parent: Digested<Block>,
    ) -> BoxFuture<'static, eyre::Result<CeremonyOutput>> {
        (self.0)(parent)
    }
}

impl std::fmt::Debug for DeferredCeremonyOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DeferredCeremonyOutput")
    }
}

#[derive(Debug)]
pub(super) struct VerifyBlock {
    pub(super) context: Context<Digest, PublicKey>,
    pub(super) block: Digested<Block>,
    pub(super) response: oneshot::Sender<VerificationReceipt>,
}

#[derive(Clone, Debug)]
pub(super) struct VerificationReceipt {
    /// Subject of the executor's completed ancestry walk.
    pub(super) subject: VerificationSubject,
    /// Time spent verifying a valid candidate, or an explicit rejection.
    pub(super) verdict: Option<Duration>,
}

impl From<Build> for Command {
    fn from(value: Build) -> Self {
        Self::Build(Box::new(value))
    }
}

impl From<VerifyBlock> for Command {
    fn from(value: VerifyBlock) -> Self {
        Self::VerifyBlock(Box::new(value))
    }
}

impl From<Update<Block>> for Command {
    fn from(value: Update<Block>) -> Self {
        Self::Finalize(value.into())
    }
}

impl Reporter for Mailbox {
    type Activity = Update<Block>;

    fn report(&mut self, update: Self::Activity) -> Feedback {
        match self.inner.unbounded_send(Message::in_current_span(update)) {
            Ok(()) => Feedback::Ok,
            Err(_) => Feedback::Closed,
        }
    }
}

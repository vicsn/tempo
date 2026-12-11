//! Whole-block admission projected from the locked Commonware release.

use super::model::{Identity, Response};

#[path = "commonware/decisions.rs"]
mod decisions;

pub(crate) use decisions::{expected_commitment, from_decoded};

/// Field equality stands for the canonical packed commitment's byte equality.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Commitment {
    pub(crate) block: u64,
    pub(crate) root: u64,
    pub(crate) context: u64,
    pub(crate) config: u64,
}

#[derive(Clone, Copy)]
pub(crate) enum ExpectedCommitment {
    Trusted(Commitment),
    Untrusted(Commitment),
}

/// One local annotation. Fields irrelevant to the trust decision are erased.
#[derive(Clone, Copy)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub(crate) enum Annotation {
    Notarization {},
    Untrusted {},
    Certified {},
    Finalized(()),
}

pub(crate) enum DecodeError {
    Config,
    Digest,
    Commitment,
}

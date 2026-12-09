//! Compiles the production acknowledgement decisions and their formal claims for extraction.

#![allow(dead_code)]

#[path = "acknowledgement.rs"]
mod acknowledgement;

#[path = "formal.rs"]
mod formal;

#[cfg(feature = "arbitrary")]
pub use formal::fuzz::{Claim, check};

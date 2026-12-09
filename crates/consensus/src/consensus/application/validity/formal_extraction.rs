//! Compiles the production validity decisions and their formal claims for extraction.

#![allow(dead_code)]

#[path = "../validity.rs"]
mod validity;

#[path = "formal.rs"]
mod formal;

#[cfg(feature = "arbitrary")]
pub use formal::fuzz::{Claim, check};

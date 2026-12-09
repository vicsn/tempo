//! Extracts the production notarization decisions and their Rust claims.

#![allow(dead_code)]

#[path = "../notarization.rs"]
mod notarization;

#[cfg(not(test))]
use notarization::supports_committee;

#[cfg(not(test))]
#[path = "formal.rs"]
pub mod formal;

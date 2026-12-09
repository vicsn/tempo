//! Extract the committee admission gate and its fresh notarization count.

#![allow(dead_code)]

#[path = "../../notarization.rs"]
mod notarization;

#[cfg(not(test))]
use notarization::supports_committee;

#[cfg(not(test))]
#[path = "../formal.rs"]
mod formal;

//! Executable claims and their modeled environment.

#[path = "formal/claims.rs"]
mod claims;
#[path = "formal/environment.rs"]
mod environment;

#[cfg(feature = "arbitrary")]
#[path = "formal/fuzz.rs"]
pub mod fuzz;

#[cfg(test)]
#[path = "formal/tests.rs"]
mod tests;

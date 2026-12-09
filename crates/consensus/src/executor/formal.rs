//! Executable verification claims beside the production decisions.

#[path = "formal/claims.rs"]
pub(crate) mod claims;
#[path = "formal/environment.rs"]
pub(crate) mod environment;
#[cfg(feature = "arbitrary")]
#[path = "formal/fuzz.rs"]
pub mod fuzz;
#[cfg(test)]
#[path = "formal/tests.rs"]
mod tests;

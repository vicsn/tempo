//! Executable claims.

#[path = "formal/claims.rs"]
mod claims;

#[cfg(feature = "arbitrary")]
#[path = "formal/fuzz.rs"]
pub mod fuzz;

#[cfg(test)]
#[path = "formal/tests.rs"]
mod tests;

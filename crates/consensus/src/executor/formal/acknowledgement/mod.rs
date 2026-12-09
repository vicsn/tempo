//! Model and claims for the executor acknowledgement boundary.

#[path = "../../acknowledgement.rs"]
mod acknowledgement;
pub mod claims;
pub mod model;
pub mod transport;

#[cfg(test)]
mod tests;

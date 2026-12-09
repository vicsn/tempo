use super::super::environment::model::Identity;

/// Distinct valid execution blocks with the same execution hash.
pub(crate) fn execution_collision<T: Identity>(identity: &T, a: u64, b: u64) -> bool {
    a != b && identity.digest(a) == identity.digest(b)
}

/// Distinct exact payloads with the same root under one coding configuration.
pub(crate) fn wire_collision<T: Identity>(identity: &T, a: u64, b: u64) -> bool {
    a != b && identity.root(a) == identity.root(b)
}

//! Execution binding for fresh proposals in both the build and verification paths.

pub(super) fn fresh_binding_matches(parent_matches: bool, context_matches: bool) -> bool {
    parent_matches && context_matches
}

/// The header and the decoded boundary outcome belong to the proposal that
/// will be submitted to execution. Only a successful header check creates it.
pub(super) struct CheckedHeader<T>(T);

impl<T> CheckedHeader<T> {
    pub(super) fn new(value: T) -> Self {
        Self(value)
    }

    /// Preserve the header result only for a positive executor verdict.
    pub(super) fn executed<D>(self, verdict: Option<D>) -> Option<(T, D)> {
        match verdict {
            Some(duration) => Some((self.0, duration)),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binding_requires_both_matches() {
        assert!(!fresh_binding_matches(false, false));
        assert!(!fresh_binding_matches(false, true));
        assert!(!fresh_binding_matches(true, false));
        assert!(fresh_binding_matches(true, true));
    }
}

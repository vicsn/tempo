use super::{
    model::{Identity, Response, accepts_whole, execution_collision, wire_collision},
    recovery::retain_wire,
};

/// **Delivered execution identity.** (Safety.) Two accepted whole blocks under the same
/// commitment agree on the execution block unless they exhibit a collision in execution identity.
/// This also applies when either response reused a certified root.
pub(crate) fn delivered_execution_agrees<T: Identity>(
    identity: &T,
    a: &Response,
    b: &Response,
    digest: u64,
    root: u64,
    a_checked: bool,
    b_checked: bool,
) -> bool {
    if !accepts_whole(identity, a, digest, root, a_checked)
        || !accepts_whole(identity, b, digest, root, b_checked)
    {
        return true;
    }
    a.execution == b.execution || execution_collision(identity, a.execution, b.execution)
}

/// **Checked wire identity.** (Safety.) Given two independently checked whole-block responses
/// to one commitment, different payloads exhibit a collision in the coding root under the
/// commitment's configuration.
pub(crate) fn checked_wire_agrees<T: Identity>(
    identity: &T,
    a: &Response,
    b: &Response,
    digest: u64,
    root: u64,
) -> bool {
    if !accepts_whole(identity, a, digest, root, true)
        || !accepts_whole(identity, b, digest, root, true)
    {
        return true;
    }
    a.wire == b.wire || wire_collision(identity, a.wire, b.wire)
}

/// **Decoded bytes preserve their provenance.** (Safety and liveness.) After an exact decode,
/// the bytes kept for re-encoding are the received bytes. An incomplete decode retains nothing.
/// The received bytes may differ from a local re-encoding of the decoded block.
pub(crate) fn decoded_wire_is_retained(unread: usize, received: u64) -> bool {
    match retain_wire(unread, received) {
        Some(kept) => unread == 0 && kept == received,
        None => unread != 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Example;

    impl Identity for Example {
        fn digest(&self, execution: u64) -> u64 {
            execution
        }

        fn root(&self, wire: u64) -> u64 {
            wire
        }
    }

    #[test]
    fn certified_root_can_be_reused_for_a_distinct_payload() {
        let a = Response {
            execution: 1,
            wire: 3,
        };
        let b = Response {
            execution: 1,
            wire: 5,
        };
        assert!(accepts_whole(&Example, &a, 1, 3, true));
        assert!(accepts_whole(&Example, &b, 1, 3, false));
        assert!(!accepts_whole(&Example, &b, 1, 3, true));
        assert!(delivered_execution_agrees(
            &Example, &a, &b, 1, 3, true, false
        ));
        assert!(checked_wire_agrees(&Example, &a, &b, 1, 3));
    }

    #[test]
    fn exact_decode_keeps_original_bytes() {
        assert!(decoded_wire_is_retained(0, 17));
        assert!(decoded_wire_is_retained(1, 17));
    }
}

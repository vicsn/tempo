use super::{
    claims::{inputs::*, *},
    environment::model::{Identity, Response, accepts_whole},
};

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
        &Example,
        &DeliveredExecutionAgrees {
            a,
            b,
            digest: 1,
            root: 3,
            a_checked: true,
            b_checked: false
        }
    ));
    assert!(checked_wire_agrees(
        &Example,
        &CheckedWireAgrees {
            a,
            b,
            digest: 1,
            root: 3
        }
    ));
}

#[test]
fn exact_decode_keeps_original_bytes() {
    assert!(decoded_wire_is_retained(&DecodedWireIsRetained {
        unread: 0,
        received: 17
    }));
    assert!(decoded_wire_is_retained(&DecodedWireIsRetained {
        unread: 1,
        received: 17
    }));
}

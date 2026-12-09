use super::{
    claims::{inputs::*, *},
    environment::{
        commonware::{Annotation, Commitment},
        model::{Identity, Response, accepts_whole},
    },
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
        context: 2,
        config: 4,
    };
    let b = Response {
        execution: 1,
        wire: 5,
        ..a
    };
    let commitment = Commitment {
        block: 1,
        root: 3,
        context: 2,
        config: 4,
    };
    assert!(accepts_whole(
        &Example,
        &a,
        commitment,
        Annotation::Untrusted {}
    ));
    assert!(accepts_whole(
        &Example,
        &b,
        commitment,
        Annotation::Certified {}
    ));
    assert!(!accepts_whole(
        &Example,
        &b,
        commitment,
        Annotation::Untrusted {}
    ));
    assert!(!accepts_whole(
        &Example,
        &Response { context: 0, ..b },
        commitment,
        Annotation::Finalized(())
    ));
    assert!(!accepts_whole(
        &Example,
        &Response { config: 0, ..b },
        commitment,
        Annotation::Finalized(())
    ));
    assert!(delivered_execution_agrees(
        &Example,
        &DeliveredExecutionAgrees {
            a,
            b,
            digest: 1,
            root: 3,
            context: 2,
            config: 4,
            a_annotation: Annotation::Untrusted {},
            b_annotation: Annotation::Certified {}
        }
    ));
    assert!(checked_wire_agrees(
        &Example,
        &CheckedWireAgrees {
            a,
            b,
            digest: 1,
            root: 3,
            context: 2,
            config: 4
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

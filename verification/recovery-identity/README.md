# Coded recovery identity, proved in Lean

`Block::read_cfg` in [`block.rs`](../../crates/consensus/src/consensus/block.rs) calls [`retain_wire`](../../crates/consensus/src/consensus/block/recovery.rs) with the framed bytes and remaining input count. Whole-block admission uses [source projections](../commonware-marshal/README.md) of the locked Commonware release's `Actor::handle_deliver` trust selection and `CodedBlock::from_decoded`. See the [verification guide](../README.md) for the method.

## What an auditor reads

- [`claims.rs`](../../crates/consensus/src/consensus/block/formal/claims.rs) Read every claim.
- [`claims/inputs.rs`](../../crates/consensus/src/consensus/block/formal/claims/inputs.rs) Read the owned inputs each claim quantifies over.
- [`claims/terms.rs`](../../crates/consensus/src/consensus/block/formal/claims/terms.rs) Read the independent identity or collision conditions.
- [`environment.rs`](../../crates/consensus/src/consensus/block/formal/environment.rs) Lists the environment modules.
- [`environment/model.rs`](../../crates/consensus/src/consensus/block/formal/environment/model.rs) Read the modeled observations and assumptions.
- [`fuzz.rs`](../../crates/consensus/src/consensus/block/formal/fuzz.rs) Review the arbitrary-input runner as test code.
- [`tests.rs`](../../crates/consensus/src/consensus/block/formal/tests.rs) Review the native examples as tests.

## What is proved

| Property | Claims | Kind |
| --- | --- | --- |
| Root reuse is selected exactly when a subscriber is certified or finalized | `expected_commitment_has_authorizing_subscriber` (Lean) | Safety |
| Accepted responses agree on execution identity or yield an execution collision | `delivered_execution_agrees` | Safety |
| Independently root-checked responses agree on wire identity or yield a root collision | `checked_wire_agrees` | Safety |
| An exact decode preserves the received wire bytes | `decoded_wire_is_retained` | Safety and liveness |

## Environment assumptions

Each response carries independently decoded execution identity, wire identity, context digest and configuration. Both admission branches check the execution digest, configuration and reconstructed commitment. The delivered claim evaluates the subscriber scan for each response. Any local certified or
finalized subscriber permits root reuse. Otherwise Commonware recomputes the root under the
selected configuration. The checked-wire claim calls that admission mode directly and compares root
operations on the exact re-encoded payloads under the same configuration.
Successful re-encoding is an input to the root operation. The native Tempo regression `recovery_preserves_execution_identity` exercises both paths through Commonware's `Coding::decode_block` using bare and string-wrapped spellings of a typed envelope.

## What is not proved

| Gap | Why |
| --- | --- |
| Hash and coding-root binding | The identity operations are arbitrary. The two agreement claims permit an exhibited collision. |
| RLP decoding, certificate authentication, async recovery, shard regeneration, erasure coding and delivery across restart | The claims receive successful decode, the selected commitment, and the annotations obtained by the actor's subscriber lookup for that key. |

## Running it

```sh
verification/check.sh recovery-identity
```

The check enables the `arbitrary` feature, which exposes `formal::fuzz::Claim` to fuzz drivers.

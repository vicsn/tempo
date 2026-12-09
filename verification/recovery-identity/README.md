# Coded recovery identity, proved in Lean

`Block::read_cfg` in [`block.rs`](../../crates/consensus/src/consensus/block.rs) calls [`retain_wire`](../../crates/consensus/src/consensus/block/recovery.rs) with the framed bytes and remaining input count. The whole-block model represents the digest and root checks in Commonware's `CodedBlock::from_decoded`. See the [verification guide](../README.md) for the method.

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
| Accepted responses agree on execution identity or yield an execution collision | `delivered_execution_agrees` | Safety |
| Independently root-checked responses agree on wire identity or yield a root collision | `checked_wire_agrees` | Safety |
| An exact decode preserves the received wire bytes | `decoded_wire_is_retained` | Safety and liveness |

## Environment assumptions

The model receives exact decoded execution and wire identities under one commitment and coding configuration. The certified root path reuses the root, whereas the independently checked path recomputes it. The native Tempo regression `recovery_preserves_execution_identity` exercises both paths through Commonware's `Coding::decode_block` using bare and string-wrapped spellings of a typed envelope.

## What is not proved

| Gap | Why |
| --- | --- |
| Hash and coding-root binding | The identity operations are arbitrary. The two agreement claims permit an exhibited collision. |
| RLP decoding, certificate authentication, async recovery, shard regeneration, erasure coding and delivery across restart | The model receives successful decode and the selected commitment, and checks only the whole-block identity branches and wire retention. |

## Running it

```sh
verification/check.sh recovery-identity
```

The check enables the `arbitrary` feature, which exposes `formal::fuzz::Claim` to fuzz drivers.

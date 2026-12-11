# Coded parent binding, proved in Lean

`Candidate::read_cfg` and `Candidate::checked_execution_context` in [`coded.rs`](../../crates/consensus/src/consensus/coded.rs) run the [parent predicates](../../crates/consensus/src/consensus/coded/parent_binding.rs). Fresh finality also runs the source-checked projections of the locked Commonware
[proposal and block validation](../commonware-marshal/README.md). The verify-time
branch identifies a re-proposal by exact equality with the selected parent
commitment. A fresh proposal must match the active coding config and selected
context tag. The routing proof connects its boundary observations to the
directly extracted release predicates. `released_verify_routing` combines the
actual packed comparator and verify-time boundary predicate, assuming the two
typed commitments and config labels correspond to the released values.
The block validator checks the fetched parent, epoch, height,
execution-parent digest, embedded context tag and context equality before the
Tempo parent predicate runs. See the [verification guide](../README.md) for the method.

## What an auditor reads

- [`claims.rs`](../../crates/consensus/src/consensus/coded/formal/claims.rs) Read every claim.
- [`claims/inputs.rs`](../../crates/consensus/src/consensus/coded/formal/claims/inputs.rs) Read the owned inputs each claim quantifies over.
- [`claims/terms.rs`](../../crates/consensus/src/consensus/coded/formal/claims/terms.rs) Read the independent identity or collision conditions.
- [`environment.rs`](../../crates/consensus/src/consensus/coded/formal/environment.rs) Lists the environment modules.
- [`environment/model.rs`](../../crates/consensus/src/consensus/coded/formal/environment/model.rs) Read the modeled observations and assumptions.
- [`environment/harness.rs`](../../crates/consensus/src/consensus/coded/formal/environment/harness.rs) Follow the call into the production parent predicate.
- [`fuzz.rs`](../../crates/consensus/src/consensus/coded/formal/fuzz.rs) Review the arbitrary-input runner as test code.
- [`tests.rs`](../../crates/consensus/src/consensus/coded/formal/tests.rs) Review the native examples as tests.

## What is proved

| Property | Claims | Kind |
| --- | --- | --- |
| Decoding compares the execution parent and the block named by the commitment | `decoded_parent_digest_matches` | Safety and liveness |
| Application acceptance binds the full selected parent | `accepted_parent_is_selected` | Safety |
| Fresh finality binds the selected parent or yields a context collision | `fresh_finality_binds_parent` | Safety |
| Both threshold quorums include honest votes | `quorums_include_honest_votes` | Safety |
| Verify-time and embedded-context re-proposal routing match the epoch-boundary rules | `reproposal_routing` | Safety and liveness |

## Environment assumptions

The context and reconstruction in `fresh_finality_binds_parent` are independent. The claim relies on an honest notarizer taking the fresh proposal path, an honest finalizer reaching Commonware block validation, and a matching pair of fresh certificates. The verifier checks the fetched parent's exact commitment before calling the application. The application can use its locally selected context or the embedded context on fallback.

The notarization and finalization each have distinct authenticated signers for the same epoch roster and proposal key. For a locally built leader proposal the matching selected context and config come from the encoder inputs. The context hash is arbitrary and the claim permits an explicit collision when the two parents disagree.

## What is not proved

| Gap | Why |
| --- | --- |
| Certificate provenance, vote behavior and selected ancestry | The model receives the quorum bounds and the relationship between advertisement, reconstruction and accepted application inputs. |
| Shard transport, decoding and boundary re-proposal admission | The routing claim covers boundary eligibility and certification inference. Fetching the epoch-boundary block, gate cancellation and persistence remain outside the projection. |

## Running it

```sh
verification/check.sh coded-parent
```

The check enables the `arbitrary` feature, which exposes `formal::fuzz::Claim` to fuzz drivers.

# Assigned shards at a fresh coded notarization, proved in Lean

The [committee-size gate](../../crates/consensus/src/consensus/coded/notarization.rs) is shared by epoch startup and transport sizing. The claims run this gate with a model of attributed fresh votes. See the [verification guide](../README.md) for the method.

## What an auditor reads

- [`claims.rs`](../../crates/consensus/src/consensus/coded/notarization/formal/claims.rs) Read every claim.
- [`claims/inputs.rs`](../../crates/consensus/src/consensus/coded/notarization/formal/claims/inputs.rs) Read the owned inputs each claim quantifies over.
- [`environment.rs`](../../crates/consensus/src/consensus/coded/notarization/formal/environment.rs) Lists the environment modules.
- [`environment/model.rs`](../../crates/consensus/src/consensus/coded/notarization/formal/environment/model.rs) Read the modeled observations and assumptions.
- [`fuzz.rs`](../../crates/consensus/src/consensus/coded/notarization/formal/fuzz.rs) Review the arbitrary-input runner as test code.
- [`tests.rs`](../../crates/consensus/src/consensus/coded/notarization/formal/tests.rs) Review the native examples as tests.

## What is proved

| Property | Claims | Kind |
| --- | --- | --- |
| An admissible count includes a decoding threshold of assigned indices | `fresh_notarization_has_assigned_shard_evidence` | Safety |
| Each counted honest vote matches its assigned index and commitment | `assigned_shard_matches_vote` | Safety |
| The disjoint counts of a fresh quorum reach the decoding threshold | `counted_quorum_has_shards` | Safety |
| An admissible fresh roster at quorum reaches the decoding threshold | `authenticated_roster_has_shards` | Safety |

## Environment assumptions

For committee size `n`, `f = floor((n-1)/3)`. A fresh notarization needs at least `n-f` distinct authenticated signers and the decoding threshold is `f+1`. The model attributes each vote independently by roster position and commitment. Commonware's `Marshaled::verify` requires the active coding configuration and fresh context before the assigned-shard subscription can succeed. The shard engine checks the full commitment, shard root, configuration and assigned index. The leader may obtain evidence from its own encoded proposal. A replayed vote inherits the evidence of its signing event. The Lean theorem `notarized_indices` proves the distinct-index conclusion for a successful scan at quorum with a bounded Byzantine count.

## What is not proved

| Gap | Why |
| --- | --- |
| Certificate provenance and assignment of signers to slots | The threshold certificate does not expose its constituent indices. Attribution assumes threshold unforgeability, key custody and the per-vote evidence contract. |
| Boundary re-proposals and encoder correctness | Boundary re-proposals skip the fresh shard wait. The local leader evidence relies on the encoder. |
| Retention, delivery, decoding, execution acceptance, replay and durable storage | The model counts evidence from the original signing event. |

## Running it

```sh
verification/check.sh notarized-shards
```

The check enables the `arbitrary` feature, which exposes `formal::fuzz::Claim` to fuzz drivers.

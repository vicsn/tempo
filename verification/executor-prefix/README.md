# Executor acknowledgement agreement, proved in Lean

The claims call the [production acknowledgement decisions](../../crates/consensus/src/executor/acknowledgement.rs)
from the [executor](../../crates/consensus/src/executor/actor.rs). The actor bounds
the durability read, retrieves the pending entry at the response height and
calls `drain_prefix` with the returned endpoint and the pending map.
`admits_redelivery` checks the independently read canonical hash. See the [verification guide](../README.md) for the method.

## What an auditor reads

- [`claims.rs`](../../crates/consensus/src/executor/formal/claims.rs) states the properties. Read every claim.
- [`claims/inputs.rs`](../../crates/consensus/src/executor/formal/claims/inputs.rs) lists the independent ordered logs, durability responses, consensus observations and Commonware history rows. Read every field.
- [`environment/model.rs`](../../crates/consensus/src/executor/formal/environment/model.rs) defines the storage and ancestry contracts. Read each observation and consistency condition.
- [`environment/model/delivery.rs`](../../crates/consensus/src/executor/formal/environment/model/delivery.rs) checks both independently supplied consensus outputs against Commonware's authenticated lineage.
- [`environment/model/output.rs`](../../crates/consensus/src/executor/formal/environment/model/output.rs) binds ordered post-floor execution acknowledgement logs to those consensus outputs and compares the overlapping positions.
- [`fuzz.rs`](../../crates/consensus/src/executor/formal/fuzz.rs) runs the same claims with symbolic execution identities. Review it as test code.
- [`tests.rs`](../../crates/consensus/src/executor/formal/tests.rs) exercises the real acknowledgement decisions and unequal-length logs observed at different times after different seals. Review it as test code.

## What is proved

| Property | Claims | Kind |
| --- | --- | --- |
| A released height is covered by a matching persisted endpoint inside the requested range. | `acknowledgement_is_covered` | Safety |
| Redelivery at or below the tracked finality floor requires a canonical hash match. | `redelivery_requires_canonical_hash` | Safety |
| Two durable releases at a shared height agree when they have consistent ancestry and the same delivered payload. | `acknowledged_prefix_agreement` | Safety |
| At independently chosen observations, either honest acknowledgement log is a prefix of the other. | `authenticated_acknowledgements_agree` | Safety |

The authenticated claim compares ordered execution block identities at two
independent observations. Chan and Pass state their consistency theorem for
transaction sequences linearized from finalized blocks. The Lean corollary
`projected_acknowledgements_agree` proves that applying the same deterministic
list-valued projection to each execution block identity and concatenating the
results preserves prefix consistency. Connecting that projection to Tempo
transaction decoding, and proving that a live actor's own outputs only grow
over time, require separate arguments.
[Simplex Consensus, Theorem 3.1](https://eprint.iacr.org/2023/463.pdf#page=14)

## Environment contracts

- Marshal delivers contiguous, ordered finalized ancestry. The pending map
  represents the unacknowledged suffix of each such stream. Each execution
  observation refers to its own authenticated branch. The actor-to-history
  projection supplies each replica's own observed consensus output prefix and
  binds its delivered payloads to the corresponding entries. Crypto attribution,
  event ordering and a common trusted epoch floor are upstream premises.
- After a VALID delivery, the executor inserts the request. At or below
  tracked finality, insertion also requires a canonical hash at the delivered
  height, equal to the delivered block's hash. Above tracked finality, the
  actor can queue a block, but cannot acknowledge it until an accepted
  forkchoice response or a checked stale response advances the tracked state.
  The stale-response path uses the same height predicate and checks the
  target's execution-layer canonical hash
  before it skips an update that would move the engine's finality backwards.
- The successful persistence read identifies one block on a contiguous durable
  ancestry. A validated execution header binds a unique parent. The common
  ancestry lookup models this hash-binding contract and the projection of a
  consensus payload to its execution block. For each executor, the disk hash
  is read on the durable endpoint's ancestry and its pending endpoint is on
  its own delivered finalized ancestry. The model checks both equations.
- A modeled observation pairs a pending range with one successful durability
  read. The production matcher rejects out-of-range responses, missing
  exact-height pending entries and conflicting digests. The actor drains
  existing entries at and below the returned endpoint, including the maximum
  height. The observed entry at the queried height can be absent even inside
  the pending range. No drain follows an
  empty pending map or a read error. The model uses equality-preserving names
  for full hashes. Each retry observes its own pending state and response.
  Each replica's response sequence is scanned until an attempt first releases
  the queried height. Either sequence can end without a release.

## What is not proved

| Gap | Why |
| --- | --- |
| Authenticated receipt and delivery projection | The model checks supplied consensus output prefixes against the authenticated history rows and each observation time in one ordinary rotating epoch. Connecting live votes, deliveries and ordered acknowledgements to those observations, including after recovery and across epochs, is an upstream obligation. |
| Transaction outputs | The logs record block heights and execution identities. Decoding transaction sequences and deriving a transaction log from a block are outside the claim. |
| Engine API transitions, storage recovery and hashing | Persistence and validated-header ancestry are supplied by the environment. The model checks each replica's consistency equations. |
| Actor scheduling, map and channel operations, waiter delivery and eventual persistence | The release claims run `drain_prefix` with a single-key observation of the ordered split. Production uses `BTreeMap::split_off`, which the pinned extractor emits as an opaque operation. The actor supplies the current range and exact-height map entry. |

## Running it

Run `verification/check.sh executor-prefix` from the repository root with the
[pinned Commonware proof checkout](../README.md). Lean uses Commonware's
independently observed output theorem at every index shared by the two logs.

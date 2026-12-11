# Executor acknowledgement agreement, proved in Lean

The claims call the [production acknowledgement decisions](../../crates/consensus/src/executor/acknowledgement.rs)
from the [executor](../../crates/consensus/src/executor/actor.rs). The actor bounds
the durability read, retrieves the pending entry at the response height and
calls `drain_prefix` with the returned endpoint and the pending map.
`admits_redelivery` checks the independently read canonical hash. See the [verification guide](../README.md) for the method.

## What an auditor reads

- [`claims.rs`](../../crates/consensus/src/executor/formal/claims.rs) states the properties. Read every claim.
- [`claims/inputs.rs`](../../crates/consensus/src/executor/formal/claims/inputs.rs) lists the independent durability response sequences and Commonware history rows. Read every field.
- [`environment/model.rs`](../../crates/consensus/src/executor/formal/environment/model.rs) defines the storage and ancestry contracts. Read each observation and consistency condition.
- [`environment/model/delivery.rs`](../../crates/consensus/src/executor/formal/environment/model/delivery.rs) uses the paired observation from Commonware's `history::evaluate_at`. Read the observation and sealing requirements.
- [`fuzz.rs`](../../crates/consensus/src/executor/formal/fuzz.rs) runs the same claims with symbolic execution identities. Review it as test code.
- [`tests.rs`](../../crates/consensus/src/executor/formal/tests.rs) exercises the real acknowledgement decisions and histories that seal at different views. Review it as test code.

## What is proved

| Property | Claims | Kind |
| --- | --- | --- |
| A released height is covered by a matching persisted endpoint inside the requested range. | `acknowledgement_is_covered` | Safety |
| Redelivery at or below the tracked finality floor requires a canonical hash match. | `redelivery_requires_canonical_hash` | Safety |
| Two durable releases at a shared height agree when they have consistent ancestry and the same delivered payload. | `acknowledged_prefix_agreement` | Safety |
| The first release at the queried height in each response sequence agrees under the paired delivery and ancestry premises. | `authenticated_acknowledgements_agree` | Safety |

## Environment contracts

- Marshal delivers contiguous, ordered finalized ancestry. The pending map
  represents the unacknowledged suffix of each such stream. Each execution
  observation refers to its own authenticated branch. The actor-to-history
  projection identifies the shared delivery row and binds each independently
  observed delivered payload to its corresponding entry. Crypto attribution,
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
| Authenticated receipt and delivery projection | The model takes Commonware's authenticated history rows and the shared trusted floor as inputs. Connecting live votes and deliveries to those rows is an upstream obligation. |
| Engine API transitions, storage recovery and hashing | Persistence and validated-header ancestry are supplied by the environment. The model checks each replica's consistency equations. |
| Actor scheduling, map and channel operations, waiter delivery and eventual persistence | The release claims run `drain_prefix` with a single-key observation of the ordered split. Production uses `BTreeMap::split_off`, which the pinned extractor emits as an opaque operation. The actor supplies the current range and exact-height map entry. |

## Running it

Run `verification/check.sh executor-prefix` from the repository root with the
[pinned Commonware proof checkout](../README.md). Lean applies Commonware's
`history.evaluate_at_agreement` to the selected delivery and both final seals.

# Executor acknowledgement agreement, proved in Lean

The claims call [`lookup_limit`, `covers_prefix` and `requires_canonical_match`](../../crates/consensus/src/executor/acknowledgement.rs)
from the [executor](../../crates/consensus/src/executor/mod.rs). The actor uses these
decisions to bound the persistence lookup, drain covered pending entries and check
canonical hashes during redelivery. See the [verification guide](../README.md) for the method.

## What an auditor reads

- [`claims.rs`](../../crates/consensus/src/executor/formal/claims.rs) states the properties. Read every claim.
- [`claims/inputs.rs`](../../crates/consensus/src/executor/formal/claims/inputs.rs) lists the independent durable observations and Commonware history rows. Read every field.
- [`environment/model.rs`](../../crates/consensus/src/executor/formal/environment/model.rs) defines the storage and ancestry contracts. Read each observation and consistency condition.
- [`environment/model/delivery.rs`](../../crates/consensus/src/executor/formal/environment/model/delivery.rs) models when a paired delivery is eligible during Commonware replay. Read the selection and sealing requirements.
- [`fuzz.rs`](../../crates/consensus/src/executor/formal/fuzz.rs) runs the same claims with symbolic execution identities. Review it as test code.
- [`tests.rs`](../../crates/consensus/src/executor/formal/tests.rs) exercises the real acknowledgement decisions and histories that seal at different views. Review it as test code.

## What is proved

| Property | Claims | Kind |
| --- | --- | --- |
| A released height is covered by a matching persisted endpoint inside the requested range. | `acknowledgement_is_covered` | Safety |
| Redelivery at or below the tracked finality floor requires a canonical hash match. | `redelivery_requires_canonical_hash` | Safety |
| Two durable releases at a shared height agree when they have consistent ancestry and the same delivered payload. | `acknowledged_prefix_agreement` | Safety |
| The paired delivery from two sealed Commonware receipt histories yields durable agreement for consistent releases at the queried height. | `authenticated_acknowledgements_agree` | Safety |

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
- The modeled observation begins once the pending entry at the read height
  exists. An empty pending map, missing pending entry, or execution-layer
  read error does not reach the drain. The driver maps full digest equality to
  each comparison in the model and drains existing entries at and below the
  persisted endpoint. Replaying delivery can produce another observation
  of the same height.

## What is not proved

| Gap | Why |
| --- | --- |
| Authenticated receipt and delivery projection | The model takes Commonware's authenticated history rows and the shared trusted floor as inputs. Connecting live votes and deliveries to those rows is an upstream obligation. |
| Engine API transitions, storage recovery and hashing | Persistence and validated-header ancestry are supplied by the environment. The model checks each replica's consistency equations. |
| Actor scheduling, map and channel operations, waiter delivery and eventual persistence | The release claims run after the relevant pending entry and successful storage read exist. They constrain durable observations. |

## Running it

Run `verification/check.sh executor-prefix` from the repository root with the
[pinned Commonware proof checkout](../README.md). Lean uses Commonware's
`causal_rotating_prefix_true` theorem to check the paired delivery.

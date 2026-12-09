# Executor acknowledgement boundary

The executor acknowledges each pending block in height order after the tracked
forkchoice state covers it and a matching persisted endpoint witnesses its
prefix. The actor calls `lookup_limit` before reading the execution layer and
`covers_prefix` before splitting the map and releasing the waiters. The model
uses those functions from the production source. Its admission check uses the
same `requires_canonical_match` predicate as the actor's replay path.

Each executor supplies its own persistence read, delivered endpoint and hash at
the queried height. The Commonware ordinary rotating-history evaluator checks
the two sets of issuance receipts. `paired_delivery` walks those same rows
using Commonware's step function. It records the selected payload pair while
both branches remain unsealed and returns it once both branches seal. The
branches may seal at different views. The Lean proof relates this traversal
to Commonware's evaluator and derives equality of the returned payloads
from the Commonware prefix theorem.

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

The Lean proof covers the height decisions and durable hash agreement under
these contracts. Establishing the contracts for the async actor, map and
channel implementation, Commonware finality and delivery, block decoding,
Engine API state transitions, storage recovery and cryptographic hashing
remains outside this target. It does not show waiter delivery or eventual
persistence.

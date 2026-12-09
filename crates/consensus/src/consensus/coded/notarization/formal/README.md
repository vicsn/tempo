# Assigned shards at a fresh coded notarization

For a committee of size \(n\), let \(f = \lfloor(n-1)/3\rfloor\). A fresh coded
notarization needs at least \(n-f\) distinct signer indices. With at most \(f\)
Byzantine signers, the honest witnesses contribute at least \(n-2f \ge f+1\)
distinct assigned indices for the same commitment. Commonware uses \(f+1\)
as the decoding threshold. An honest proposer can contribute its locally
encoded index. At least \(f\) of the honest witnesses checked their assigned
shards on the peer path.

## Production boundary

- Tempo installs the epoch signer scheme and configures the coded application
  and shard engine with the same epoch scheme provider. Its supported
  committee-size check is shared by epoch startup and transport sizing.
- In Commonware v2026.11.0, the BLS threshold scheme checks the sharing
  threshold against `N3f1::quorum`. Certificate provenance assumes honest
  key custody and threshold unforgeability. The recovered certificate does
  not expose its constituent signer indices.
- `Marshaled::verify` checks the coding configuration and fresh proposal
  context before a signer can receive `true` from the assigned-shard
  subscription. The shard engine keys the subscription by full commitment.
  It checks the shard with that commitment's configuration and root and the
  signer's assigned index before notifying the subscriber. Reconstructing
  from gossip does not itself satisfy that subscription.
- `Round::can_construct_notarize` requires a verified proposal. The local
  leader can verify its own proposal without the peer subscription.
  `CodedBlock::encode` constructs and retains the shards and the commitment
  together on the proposal path, so the local witness relies on encoder
  correctness. A replayed vote inherits the evidence of its original signing
  event. The count is about those events and does not require rechecking a
  replayed vote's shard.
- Boundary re-proposals skip the fresh assigned-shard wait and fall outside
  the claim. A reconstruction attempt requires actually obtaining the shard
  bytes. Retention, delivery, canonical decoding, execution acceptance and
  durable storage have separate proof obligations.

The executable Rust model states the cardinality premises and uses the same
committee-size check as production. The Aeneas proof checks the arithmetic
and machine bounds for every model input. The Rust roster scanner indexes each independently attributed signer by its
assigned committee position and ties each honest vote to evidence for the
same fresh commitment. Snapshots with an unsupported honest vote violate
the per-vote honesty premise. The roster claim subtracts the Byzantine
and local proposer slots from the quorum, then compares the independently
counted, checked peer slots against the remainder. Its per-vote evidence
premise comes from the Commonware integration. The proof does not extract the asynchronous
Commonware marshal, replay, or cryptography.

Run `cargo test --manifest-path verification/notarized-shards/Cargo.toml`,
`verification/extract.sh notarized-shards`, and `cd verification/notarized-shards/lean && lake build`.

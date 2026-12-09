# Tempo executor acknowledgement agreement

The [executor model and environment contracts](../../crates/consensus/src/executor/formal/acknowledgement/README.md)
describe how the extracted production decisions compose with ordered finalized delivery.

- `acknowledgement_is_covered` bounds release to the matching persisted prefix.
- `redelivery_requires_canonical_hash` checks the tracked-finality admission rule.
- `acknowledged_prefix_agreement` proves the local rule for releases at a
  common height with a matched delivered payload.
- `authenticated_acknowledgements_agree` checks the selection of that payload
  from Commonware's rotating issuance history and connects both replicas'
  independent durable observations to it.

Run from the repository root.

```sh
cargo test --locked --manifest-path verification/executor-prefix/Cargo.toml
verification/extract.sh executor-prefix
(cd verification/executor-prefix/lean && lake build)
```

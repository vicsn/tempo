# Tempo coded recovery identity

Two whole-block responses under one coding commitment agree on the execution block
unless the responses exhibit an execution-digest collision. Wire agreement additionally
requires both roots to have been established from the corresponding payloads, and it
requires coding-root binding under the commitment's configuration. Certification alone
does not establish that a peer used the original wire encoding.

The executable claims and assumptions are under
`crates/consensus/src/consensus/block/formal/`. `Block::read_cfg` calls the extracted
`retain_wire` with the exact framed bytes and the execution decoder's remaining byte
count. Tempo's delivery projection in `coded::execution_block` obtains the digest from
the sealed execution block. This code is exercised in the native regression.

The whole-block acceptance model follows the digest and root branches in pinned
Commonware's `CodedBlock::from_decoded`. The Lean claims quantify over arbitrary total
execution digest and coding root functions. The model is checked against a native
example using Tempo's RLP codec and Commonware's actual `Coding::decode_block`
entry point, with the same commitment used on both trust paths. The example shows
that the decoder accepts a bare typed envelope and its string-wrapped spelling,
retains each spelling, and projects the same execution block. The checked path
rejects the alternate spelling against the original root, while the trusted path
returns the original commitment with the alternate bytes.

The proof covers the production byte retention rule and the specified whole-block
acceptance model. It does not verify the RLP decoder, Commonware's async recovery
or shard regeneration, erasure coding, certificate authentication, or executor
delivery across restart. Digest and root binding remain explicit collision
conditions. No runtime change recomputes a trusted root.

```sh
cargo test --locked --manifest-path verification/recovery-identity/Cargo.toml
cargo test --locked -p tempo-consensus --lib recovery_preserves_execution_identity
sh verification/extract.sh recovery-identity
(cd verification/recovery-identity/lean && lake build)
```

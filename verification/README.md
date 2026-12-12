# Tempo consensus verification

Start with [`authenticated_acknowledgements_agree`](#rust-claims-by-importance),
the claim that independently observed honest acknowledgement logs are prefix comparable.

Tempo's lockfile resolves Commonware 2026.11.0 (release commit
`2a4fd93e2253748188ebcb17fe6ce9e4d7eff7bc`). The extraction checks the Commonware versions, registry source and checksums in
Cargo.lock against the reviewed entries in commonware.lock.

The two composition proofs below use an additional, pinned Commonware proof
checkout. Its voter includes a finalized-floor guard in `construct_notarize`
that the registry release lacks. Applying its authenticated-history theorem to
a released node requires evidence that the node's actual votes and deliveries
satisfy the Rust transcript premises, including after recovery.

Each target compiles the Rust claim and the production decisions it exercises. Start at the
component's `formal.rs`. In `formal/claims.rs` each function states one property, and
`formal/claims/inputs.rs` defines the owned input named for it. Read the component's
environment alongside the claim for the evidence supplied by callers. Applying a theorem to
a live node requires evidence for any async caller, cryptographic operation or durable write
represented by an input.

The coverage line in each claim counts distinct Rust source lines in functions
reachable within its extracted crate. The trusted share covers the statement,
assumptions and plumbing in formal modules. The remaining share is production
code. The source-checked Marshal projections under `formal/environment/commonware`
count as trusted plumbing. For composed claims, the percentage covers Tempo.
The imported Simplex functions are measured in the Commonware checkout.

| Target | Production boundary |
| --- | --- |
| [executor-prefix](executor-prefix/README.md) | Execution hashes at durably acknowledged heights |
| [finalized-validity](finalized-validity/README.md) | Application checks supporting a fresh finalization |
| [coded-parent](coded-parent/README.md) | Selected parent and reconstructed coded candidate |
| [recovery-identity](recovery-identity/README.md) | Execution identity and recovered wire bytes |
| [epoch-boundary](epoch-boundary/README.md) | Header and committee used at an epoch transition |
| [follower-finality](follower-finality/README.md) | Finalizations accepted under the learned epoch authority |
| [notarized-shards](notarized-shards/README.md) | Honest assigned shard indices behind a fresh coded quorum |

## Rust claims by importance

1. [`authenticated_acknowledgements_agree`](../crates/consensus/src/executor/formal/claims.rs#L24)
2. [`acknowledged_prefix_agreement`](../crates/consensus/src/executor/formal/claims.rs#L53)
3. [`certified_application_witness`](../crates/consensus/src/consensus/application/validity/formal/claims.rs#L17)
4. [`finalized_subject_is_valid`](../crates/consensus/src/consensus/application/validity/formal/claims.rs#L39)
5. [`fresh_finality_binds_parent`](../crates/consensus/src/consensus/coded/formal/claims.rs#L24)
6. [`finality_after_boundary`](../crates/consensus/src/finalization_verifier/formal/claims.rs#L13)
7. [`authenticated_roster_has_shards`](../crates/consensus/src/consensus/coded/notarization/formal/claims.rs#L14)
8. [`delivered_execution_agrees`](../crates/consensus/src/consensus/block/formal/claims.rs#L21)
9. [`acknowledgement_is_covered`](../crates/consensus/src/executor/formal/claims.rs#L75)
10. [`binds_finality`](../crates/consensus/src/finalization_verifier/formal/claims.rs#L58)
11. [`boundary_admission`](../crates/consensus/src/epoch/manager/boundary/formal/claims.rs#L12)
12. [`binds_boundary`](../crates/consensus/src/finalization_verifier/formal/claims.rs#L97)
13. [`fresh_witness_has_passed_all_checks`](../crates/consensus/src/consensus/application/validity/formal/claims.rs#L83)
14. [`accepted_parent_is_selected`](../crates/consensus/src/consensus/coded/formal/claims.rs#L66)
15. [`redelivery_requires_canonical_hash`](../crates/consensus/src/executor/formal/claims.rs#L94)
16. [`fresh_notarization_has_assigned_shard_evidence`](../crates/consensus/src/consensus/coded/notarization/formal/claims.rs#L33)
17. [`assigned_shard_matches_vote`](../crates/consensus/src/consensus/coded/notarization/formal/claims.rs#L49)
18. [`checked_wire_agrees`](../crates/consensus/src/consensus/block/formal/claims.rs#L44)
19. [`reproposal_routing`](../crates/consensus/src/consensus/coded/formal/claims.rs#L83)
20. [`callback_preserves_checked_subject`](../crates/consensus/src/consensus/application/validity/formal/claims.rs#L106)
21. [`counted_quorum_has_shards`](../crates/consensus/src/consensus/coded/notarization/formal/claims.rs#L78)
22. [`decoded_parent_digest_matches`](../crates/consensus/src/consensus/coded/formal/claims.rs#L116)
23. [`decoded_wire_is_retained`](../crates/consensus/src/consensus/block/formal/claims.rs#L64)
24. [`retires_fallbacks`](../crates/consensus/src/finalization_verifier/formal/claims.rs#L121)
25. [`quorums_include_honest_votes`](../crates/consensus/src/consensus/coded/formal/claims.rs#L129)

## Running the checks

Run `verification/check.sh TARGET` from the repository root. It runs the Rust tests,
re-extracts the target, compares the generated Lean definitions, and builds its
theorems. The extraction uses Charon `nightly-2026.10.31` and Aeneas
`build-2b9e3ea`. Set `CHARON` and `AENEAS` to point to those binaries if they
are outside the hax tool cache. Lake uses each target's pinned Lean version.

`CommonwareVerification.Check` checks the type and axioms of each claim's
`.holds` theorem. Its `claim%` macro quantifies over Rust inputs and permits
trait operations to be assumed to return. `CommonwareVerification.Prelude`
adapts the result monad name emitted by the pinned extractor.

The finalized-validity and executor-prefix targets import the companion
Commonware Simplex proof from a sibling checkout named
`monorepo-simplex-auditable`. Its Simplex verification target must include the
authenticated quorum and causal rotating ancestry modules. Extraction
checks the companion Rust crate, production decision sources, generated semantics,
and imported proof modules against
`commonware-proof.sha256`. The manifest pins the sources from
`98c4b73c8dcd1065af927ea7907c29ecbe463d75`. The composed claims use its authenticated issuer
witness and independently observed consensus output logs. Both compositions
refer to the companion Rust crate by path. The manifest lists their companion
source dependencies.
`Cargo.lock` continues to select the registry release above.
During extraction, the linker compares copies of Commonware declarations to the
pinned owner's generated definitions and binds external functions to their
Rust-qualified names. Lean checks the imported functions against the types
Aeneas emitted for their callers.

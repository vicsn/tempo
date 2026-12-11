# Tempo consensus verification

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
| [finalized-validity](finalized-validity/README.md) | Application checks supporting a fresh finalization |
| [coded-parent](coded-parent/README.md) | Selected parent and reconstructed coded candidate |
| [recovery-identity](recovery-identity/README.md) | Execution identity and recovered wire bytes |
| [epoch-boundary](epoch-boundary/README.md) | Header and committee used at an epoch transition |
| [executor-prefix](executor-prefix/README.md) | Execution hashes at durably acknowledged heights |
| [follower-finality](follower-finality/README.md) | Finalizations accepted under the learned epoch authority |
| [notarized-shards](notarized-shards/README.md) | Honest assigned shard indices behind a fresh coded quorum |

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
`27f53c9817d2185c8b3ea414152f5886b63ce915`. The composed claims use its authenticated issuer
witness and paired history observation, including their generated source locations. Both compositions refer to the companion
Rust crate by path. The manifest lists their companion source dependencies.
`Cargo.lock` continues to select the registry release above.
During extraction, the linker compares copies of Commonware declarations to the
pinned owner's generated definitions and binds external functions to their
Rust-qualified names. Lean checks the imported functions against the types
Aeneas emitted for their callers.

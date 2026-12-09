# Tempo consensus verification

Tempo's lockfile resolves Commonware 2026.11.0 (release commit
`2a4fd93e2253748188ebcb17fe6ce9e4d7eff7bc`). The extraction checks the Commonware versions, registry source and checksums in
Cargo.lock against the reviewed entries in commonware.lock.

The two composition proofs below use an additional, pinned Commonware proof
checkout. Its voter includes a finalized-floor guard in `construct_notarize`
that the registry release lacks. Applying its authenticated-history theorem to
a released node requires evidence that the node's actual votes and deliveries
satisfy the Rust transcript premises, including after recovery.

Each target compiles a Rust assertion alongside the production decisions it exercises.
Read the component's `formal/` files for the assertion, its inputs and its assumptions.
Scope a theorem to those inputs and decisions. An async caller, a cryptographic
operation or a durable write represented by an input needs its own evidence when
applying the result to a live node.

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
`commonware-proof.sha256`. The reviewed proof snapshot is available in
Commonware commit `9c637e26c4e3c1fffea1af34548c76157ee31703`. The other targets
only require this repository. Both compositions refer to the companion Rust
crate by path. During extraction, the linker compares copies of Commonware
declarations to the pinned owner's generated definitions and binds external
functions to their Rust-qualified names. Lean checks the imported functions
against the types Aeneas emitted for their callers. The seven target names are `finalized-validity`,
`coded-parent`, `recovery-identity`, `epoch-boundary`, `executor-prefix`,
`follower-finality`, and `notarized-shards`.

# Locked Commonware Marshal decisions

The coded-parent, recovery-identity and notarized-shards targets use Rust source
projections from the crates.io `commonware-consensus` 2026.11.0 archive selected
by Tempo's `Cargo.lock`. Before compiling a target, its build script checks the
archive's SHA-256 and compares the target's checked-in `decisions.rs` to a fresh
projection. Charon extracts MIR from these same compiled Rust files. The checked-in
files keep extracted source paths stable. The notarized-shards target also checks the
locked `commonware-utils` archive for `N3f1::max_faults` and `Faults::quorum`. The
projection evaluates their arithmetic and the `coding_config_for_participants`
minimum under Tempo's production-supported committee range.

Run `cargo fetch --locked` from the Tempo root if the archive is missing from the
Cargo cache. To regenerate a projection, run `python3 verification/commonware-marshal/project.py`
with the target's Cargo package name and rerun its extraction. The checker performs
no network requests.

The projection script identifies the release function and selected source span for
each decision. Review its replacements alongside the target's
`formal/environment/commonware.rs` and `formal/environment/model.rs`. These are
source-checked, synchronous projections. Applying their theorems to a live node
requires the input correspondences below.

| Target | Release source projected | Input correspondence |
| --- | --- | --- |
| Coded parent | `marshal/coding/marshaled.rs` (`Marshaled::verify`), `marshal/coding/validation.rs` (`validate_proposal`, `validate_block`), and `marshal/application/validation.rs` (verify-time and inferred certify-time re-proposal eligibility) | Active config, computed context tags, decoded fields and epoch lookup. The four typed commitment fields represent a canonical packed commitment, so equality of all four means commitment equality. The context labels preserve equality of the leader and round fields. |
| Recovery identity | `marshal/core/actor.rs` (`Actor::handle_deliver`, `Key::Block` branch) and `marshal/coding/types.rs` (`CodedBlock::from_decoded`) | Each response supplies the annotations for the selected key in subscriber order. The projection evaluates the released short-circuit test with an indexed slice loop. Digest, context-tag and root results come from exact decoding and the actual identity operations. A failed re-encoding rejects before admission. |
| Notarized shards | `marshal/coding/shards/engine.rs` (`on_network_shard`, `verify_assigned_shard`, `disperse_shards`, `mark_proposed`, `is_assigned_shard_ready`), `marshal/coding/marshaled.rs` (fresh signer branch of `Marshaled::verify`) and `marshal/application/gates.rs` (`forward`) | The identified peer's index and exact commitment key, successful or failed `C::check`, a local cached dispersal record, and the assigned-shard response while the consensus receiver remains open. |

The adapters leave the release dependency intact. They cover neither asynchronous
execution nor the code that produces and preserves observations at these boundaries.
The claims assume certificate attribution and authentication, hash and coding
operations, and the correspondence from a real callback or decode to the projected
inputs where applicable.

## Direct extraction of the release

`verification/check.sh coded-parent` also compiles the SHA-verified release
archive using its own lockfile. It checks the fresh extraction of
`is_valid_reproposal_at_verify`, `is_inferred_reproposal_at_certify`, and
`types::coding::Commitment::eq` against `TempoParentBinding/Gen/Release`.
The re-proposal proofs quantify over `Epocher::last` and connect its result to
the corresponding Rust claim inputs. The comparator proof covers all 100
stored bytes. Its application to the four typed fields assumes the
representation correspondence for the two commitments.

Direct extraction of `validate_proposal`, `validate_block`, and
`CommitmentRecord::is_assigned_shard_ready` reaches dependencies using a dynamic
trait in `commonware_codec::Error` and generic associated types in
`commonware_parallel::Strategy`. The extractor reports unsupported coroutines
for `CodedBlock::from_decoded` and `Actor::handle_deliver`. The Rust claims
use the source-checked projections to exercise these decisions.

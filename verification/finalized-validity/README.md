# Fresh finalized block validity, proved in Lean

The claims exercise the [application validity decisions](../../crates/consensus/src/consensus/application/validity.rs)
used by [`Inner::build` and `Inner::verify_header`](../../crates/consensus/src/consensus/application/impl.rs).
Both call `fresh_binding_matches` to compare the execution parent and full stamped
Tempo consensus context. Verification also uses `CheckedHeader::new` and
`CheckedHeader::executed` to carry the boundary verdict through execution.
See the [verification guide](../README.md) for the method.

## What an auditor reads

- [`claims.rs`](../../crates/consensus/src/consensus/application/validity/formal/claims.rs) states the properties. Read every claim.
- [`claims/inputs.rs`](../../crates/consensus/src/consensus/application/validity/formal/claims/inputs.rs) lists the finalized subject, application receipts and attributed share inputs. Read every field.
- [`environment/model/evidence.rs`](../../crates/consensus/src/consensus/application/validity/formal/environment/model/evidence.rs) describes when each kind of witness is eligible. Read the vote and receipt assumptions.
- [`environment/model/quorum.rs`](../../crates/consensus/src/consensus/application/validity/formal/environment/model/quorum.rs) models the attributed certificate shares, fault budget and receipt admission. Read which slot supplies each witness and when the scan rejects a transcript.
- [`fuzz.rs`](../../crates/consensus/src/consensus/application/validity/formal/fuzz.rs) runs the same claims with a symbolic commitment. Review it as test code.
- [`tests.rs`](../../crates/consensus/src/consensus/application/validity/formal/tests.rs) exercises real validity decisions on modeled evidence. Review it as test code.

## What is proved

| Property | Claims | Kind |
| --- | --- | --- |
| An eligible fresh witness records each applicable check. | `fresh_witness_has_passed_all_checks` | Safety |
| The witness checks the finalized subject or two block identities open the same commitment. | `finalized_subject_is_valid` | Safety |
| An admitted finalize quorum and its observations supply a checked witness or commitment collision. | `certified_application_witness` | Safety |

## Witnesses by epoch mode

| Epoch mode | Witness certificate | Evidence from the pinned Commonware 2026.11.0 paths |
| --- | --- | --- |
| Inline | Matching notarization | `standard/inline.rs` gets a fresh affirmative verification through `run_app_verify` or a fresh local build through `application/build.rs`. Inline certification without a usable gate fetches and persists the notarized block. It can finalize-vote without running verification. |
| Deferred | Finalization | `standard/deferred.rs` permits optimistic notarization. Fresh certification with a gate waits for application validity and persistence. Its fresh no-gate fallback uses the block's embedded context and runs deferred verification. A staged local proposal can certify through the build path. |
| Coded | Finalization | `coding/marshaled.rs` permits shard-first notarization. Fresh certification waits for reconstructed candidate verification and persistence, including the fresh embedded-context fallback when local verification is absent. A staged local proposal can certify through the build path. |

## Premises to instantiate

- Simplex authenticates distinct signers and binds votes to the same proposal.
  The matching notarization for Inline and the finalization for Deferred or
  Coded each contain more signers than the Byzantine bound. Certificate
  verification supplies distinct signers and their independently attributed
  shares. The corollary uses the upstream threshold and finalize-issuance
  decisions to select an honest finalizer with a matching prior notarization. Inline then selects an honest
  signer from that prior notarization's attributed bitmap and checks its own
  receipt index, proposal subject and time before admission. The standalone
  Rust finalization claim uses the pinned Commonware `Member` rows,
  `NotarizeReceipt` slots, threshold arithmetic and `admitted_before` check.
  It scans the authenticated finalize bitmap and checks the fault budget across
  all committee slots. In Inline mode it also scans the prior notarization
  slots of an honest finalizer. Without a checked witness the admitted share
  count in either scan can be no greater than the fault count.
- Honest validators use the same wrapper mode within the epoch. Tempo's
  standard factory selects by the preceding boundary timestamp. Configuration
  agreement, including whether coded mode is enabled, is a premise.
- The commitment model uses a deterministic map from execution block identity
  to the certified commitment in the selected epoch mode. The commitment
  binds the finalized execution block to the block the witness built or
  verified. The witness's voting parent and consensus context are authenticated
  for that proposal. In standard modes
  the block digest binds the header. In coded mode this needs the coding
  commitment's binding to its reconstruction and context. Recovery of a fresh
  proposal via an embedded context also needs the honest notarization evidence
  linking that context to the actual proposal. The Rust claim compares independently supplied subjects and reports a collision
  if distinct blocks open the same commitment.
- For a remote proposal, the application uses one yielded `block` throughout
  `Inner::verify`. `verify_header` checks its binding and checks dealer data
  or decodes the boundary outcome. `verify_block` submits that block to the
  executor and an affirmative verdict proceeds through the timestamp wait.
  `Ok(None)` rejects and an unavailable executor abstains by remaining pending.
  A boundary proposal needs the resolved parent from the same ancestry, and a
  successful DKG result comparison. Before T15 the comparison includes the
  outcome derived from parent state. From T15 execution checks the
  state-derived fields and consensus compares the ceremony output.
- For a locally built proposal, the application relies on an honest local
  builder operating on the resolved execution parent. `Inner::build` supplies
  the timestamp, context, and dealer data or a ceremony output tied to that
  parent. The payload builder executes and assembles the payload, and the
  returned payload passes the fallible block constructor and the binding
  check. The builder does not replay the remote verifier. Equivalence of the
  built payload's applicable header, execution, and DKG validity to the remote
  validity contract remains a refinement premise.

## What is not proved

| Gap | Why |
| --- | --- |
| Genesis and re-proposals | Boundary re-proposals reuse earlier evidence, including the inferred branch when recovery has only embedded context. The claims apply to fresh proposals. |
| Signature verification and callback attribution | The application observations and indexed shares model authenticated signers tied to the same proposal and time. |
| Full coding-commitment binding | Coded mode projects the execution digest from the voting commitment. Binding that commitment to reconstruction and context requires its own argument. |
| Async orchestration, recovery, execution and builder correctness | The model takes the outcomes of the header, execution and DKG checks as observations. The build path relies on the builder contract above. |

## Running it

Run `verification/check.sh finalized-validity` from the repository root with the
[pinned Commonware proof checkout](../README.md). Lean also checks the
`TempoFreshValidity.certified_application_witness` corollary over attributed signers.

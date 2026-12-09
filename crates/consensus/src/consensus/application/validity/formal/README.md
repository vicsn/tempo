# Fresh finalized block validity

For a fresh finalized proposal, an honest witness has evidence of Tempo
validity for the same execution block, parent and consensus context. This
claim concerns the first proposal of the block. Commonware's boundary
re-proposal paths reuse earlier evidence, including an inferred re-proposal
branch when recovery has only the embedded context. Genesis and re-proposals
require separate arguments.

`Inner::build` and `Inner::verify_header` share the production
`fresh_binding_matches` check. The former checks the execution parent and
the full stamped Tempo consensus context of the builder's returned block
before either wrapper stages it. The latter applies the same test to the
block being verified. `Coded` uses those same entry points after projecting
the execution digest out of the voting commitment. The projection checks the
execution identity. Full coding-commitment binding is a separate obligation.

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
  returned payload passes the fallible block constructor and the new binding
  check. The builder does not replay the remote verifier. Equivalence of the
  built payload's applicable header, execution, and DKG validity to the remote
  validity contract remains a refinement premise.

The extracted Rust model distinguishes build and verification evidence,
optimistic notarization, and durability-only certification. Its checked
claim rules out either fast path as the selected witness and requires each
applicable check to pass. The executable composition
`certified_application_witness` excludes an admitted quorum with no checked
witness or collision. Inline uses the notarize share slots attached to the
prior notarization of an honest finalizer. Deferred and Coded use that
finalizer's own application receipt. Both call the checked transport on
independently supplied block, parent and context identities. An inadmissible
transcript leaves the implication without an obligation, including missing
observations that the honest execution premises require for an eligible
share. Cryptographic attribution, the identity of each callback receipt,
and the equivalence of local build to remote validity remain external premises.

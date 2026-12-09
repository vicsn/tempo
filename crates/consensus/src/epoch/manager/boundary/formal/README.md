# Validator epoch boundary

`claims::boundary_admission` runs the same `Boundary::bind_floor` as
`epoch::manager::Actor::enter`. It tests the acceptance decision with independent
header, finalized archive, and DKG inputs. Aeneas extracts the Rust gate and claim.
Lean checks the claim for every modeled input and proves that the gate preserves
any accepted payload at its original type.

- **Standard consensus.** Marshal's `get_info` supplies the finalized height and
  execution digest. The gate compares these against the header read from the
  finalized execution provider or Marshal. The header's timestamp selects the
  elector and the inline/deferred application. Its decoded outcome names the
  incoming epoch, public polynomial, and ordered participants of the new scheme.
- **Coded consensus.** Marshal's finalization at the expected height supplies the
  outgoing epoch and typed coding commitment. Only the commitment's execution
  digest is compared against the header. The full commitment, including its
  coding root, context digest and configuration, is passed to Simplex.
- **Restart and genesis.** Restart enters through the same gate with the
  recovered DKG state and the existing finalized stores. Genesis takes the
  header from the local chain spec and the configured floor for its mode. It
  has no outgoing certificate. The genesis outcome still checks the epoch and
  committee before installation.
- **Boundary re-proposal.** The gate uses the certificate epoch and payload.
  Commonware's coded `Marshaled` reuses `parent.commitment()` when re-proposing
  the boundary in a later view. The embedded view and certificate view may
  differ, and the gate admits the exact certified floor at either view.

## Assumptions and limits

The production caller computes the last height from its configured epocher. In
the model, identities are equality tokens. In production the execution header
hash commits to its number, timestamp, and extra data, subject to the hash's
collision resistance. The committee comparison is equality of the decoded
public polynomial and ordered participants.

The proof assumes the finalized archive entry is authentic for that height,
including through startup and restart. Standard mode obtains this commitment
from Marshal's finalized-block or finalization archive, so an individual
certificate may be absent. Non-genesis coded mode explicitly requires the
stored finalization. The gate checks the evidence it consumes. The async
actors, archive recovery, cryptographic verification, hash and DKG codec stay
outside the extraction. Authentication of startup tip ancestry and historical
snapshot contents remains an upstream obligation. The certificate view and
hardfork schedule also stay outside the model. The actor passes the admitted
timestamp directly to the applicable selection functions.

From the Tempo repository root, run:

```sh
cargo test --locked --manifest-path verification/epoch-boundary/Cargo.toml
sh verification/extract.sh epoch-boundary
(cd verification/epoch-boundary/lean && lake build)
```

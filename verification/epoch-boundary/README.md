# Validator epoch admission, proved in Lean

`Actor::enter` in [`manager.rs`](../../crates/consensus/src/epoch/manager/actor.rs) calls [`Boundary::bind_floor`](../../crates/consensus/src/epoch/manager/boundary.rs). See the [verification guide](../README.md) for the method.

## What an auditor reads

- [`claims.rs`](../../crates/consensus/src/epoch/manager/boundary/formal/claims.rs) Read every claim.
- [`claims/inputs.rs`](../../crates/consensus/src/epoch/manager/boundary/formal/claims/inputs.rs) Read the owned inputs each claim quantifies over.
- [`environment.rs`](../../crates/consensus/src/epoch/manager/boundary/formal/environment.rs) Lists the environment modules.
- [`environment/model.rs`](../../crates/consensus/src/epoch/manager/boundary/formal/environment/model.rs) Read the modeled observations and assumptions.
- [`fuzz.rs`](../../crates/consensus/src/epoch/manager/boundary/formal/fuzz.rs) Review the arbitrary-input runner as test code.
- [`tests.rs`](../../crates/consensus/src/epoch/manager/boundary/formal/tests.rs) Review the native examples as tests.

## What is proved

| Property | Claims | Kind |
| --- | --- | --- |
| Epoch admission checks the boundary evidence and preserves the floor | `boundary_admission` | Safety and liveness |

## Environment assumptions

Standard mode obtains the finalized execution identity from Marshal. In coded mode, the stored outgoing finalization supplies the execution identity and the full coding commitment. The gate preserves that commitment with the selected timestamp. Genesis has no outgoing certificate and uses the configured floor. Restart enters the same gate with recovered DKG state and finalized stores. The gate takes the certificate epoch as evidence and leaves the certificate view unconstrained. The separate Lean theorem `bind_floor_preserves` establishes payload preservation for any floor type.

## What is not proved

| Gap | Why |
| --- | --- |
| Authenticity of finalized entries, startup ancestry and recovery | The model receives archive and header observations. |
| Cryptography, execution header hashing, DKG codec and epoch scheduling | The caller supplies equality of the decoded polynomial and ordered participants, execution digests and expected epoch heights. |

## Running it

```sh
verification/check.sh epoch-boundary
```

The check enables the `arbitrary` feature, which exposes `formal::fuzz::Claim` to fuzz drivers.

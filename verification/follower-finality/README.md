# Follower finality, proved in Lean

`FinalizationVerifier::decode_and_verify` in [`finalization_verifier/mod.rs`](../../crates/consensus/src/finalization_verifier/mod.rs), the follower, the header stream and the scheme provider call the extracted [rules](../../crates/consensus/src/finalization_verifier/rules.rs). See the [verification guide](../README.md) for the method.

## What an auditor reads

- [`claims.rs`](../../crates/consensus/src/finalization_verifier/formal/claims.rs) Read every claim.
- [`claims/inputs.rs`](../../crates/consensus/src/finalization_verifier/formal/claims/inputs.rs) Read the owned inputs each claim quantifies over.
- [`environment.rs`](../../crates/consensus/src/finalization_verifier/formal/environment.rs) Lists the environment modules.
- [`environment/model.rs`](../../crates/consensus/src/finalization_verifier/formal/environment/model.rs) Read the modeled observations and assumptions.
- [`fuzz.rs`](../../crates/consensus/src/finalization_verifier/formal/fuzz.rs) Review the arbitrary-input runner as test code.
- [`tests.rs`](../../crates/consensus/src/finalization_verifier/formal/tests.rs) Review the native examples as tests.

## What is proved

| Property | Claims | Kind |
| --- | --- | --- |
| Accepted finality binds its block and the selected epoch verifier | `binds_finality` | Safety |
| Boundary installation binds the authenticated transition | `binds_boundary` | Safety and liveness |
| Rotation retires later fallback scopes and preserves other scopes | `retires_fallbacks` | Safety and liveness |
| Successor-epoch finality uses its installed boundary key | `finality_after_boundary` | Safety |

## Environment assumptions

The follower learns live boundaries from Marshal's finalized delivery. The header stream verifies the sparse tip and checks fetched chunks against planned hashes before learning a boundary. Startup uses configured or persisted trust, or the stream caller's start hash. Fallback across unknown epochs depends on the configured or most recently observed key remaining authoritative.

## What is not proved

| Gap | Why |
| --- | --- |
| BLS verification, codec, height mapping, and header and body integrity | The model receives these observations. |
| Authenticity of Marshal delivery and stream ancestry | The model receives tip acceptance and a separate ancestry link. |
| Concurrent Marshal requests and rollback after learning a rotation | The claims cover the policy at the point of observation. |

## Running it

```sh
verification/check.sh follower-finality
```

The check enables the `arbitrary` feature, which exposes `formal::fuzz::Claim` to fuzz drivers.

# Follower finality

`FinalizationVerifier::decode_and_verify` checks the body against its header, decodes the
certificate, binds its proposal to the block and the epoch containing its height, and verifies
against an authenticated epoch scheme or the eligible network identity fallback.

The extracted functions in `finalization_verifier/rules.rs` are called by the verifier, follower
driver, header stream, and scheme provider. The executable model and claims in
`finalization_verifier/formal/` compose those functions with the results of the operations that
supply their inputs. Lean checks the following claims using the shared `#check_claims` command.

- `binds_finality` checks that every accepted block matches the signed digest and height epoch, has a
  valid body, and has a valid signature under the selected verifier. An epoch-specific verifier
  takes precedence even if verification under the fallback would succeed.
- `binds_boundary` checks the live transition once a verified tip and a link to that tip are
  supplied. Only the boundary height can install a verifier and the DKG outcome must name its
  successor epoch.
- `retires_fallbacks` checks the scheme provider's filter. A learned rotation removes speculative
  scopes at and after its epoch while retaining known epoch-specific and earlier historical scopes.

- `finality_after_boundary` composes authenticated ancestry, the boundary installation
  gate, and signature verification under the resulting successor-epoch scope.

## Caller obligations

The follower driver routes verified events to Marshal. It learns the live boundary only from
Marshal's finalized block delivery and acknowledges that block after observing its identity.
The header stream verifies the sparse tip and checks each fetched chunk against the planned hashes
before learning any boundary in that chunk. Startup separately relies on configured or durable
local trust and the driver startup checks, or on the header stream's caller-supplied start hash.
These are production call sites and regression-test obligations. The proof treats BLS verification,
codec behavior, height mapping, execution header and body commitment checks, Marshal delivery and
the stream's hash-chain checks as supplied results. It proves the post-observation cache filter,
without modeling concurrently in-flight Marshal operations or rollback of finality accepted
before an identity change was observed. Fallback across unknown epochs continues to depend on
the configured or most recently observed key remaining authoritative for the target epoch.

Run `verification/extract.sh follower-finality` and then `lake build` in `verification/follower-finality/lean`.

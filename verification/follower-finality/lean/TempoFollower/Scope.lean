import CommonwareVerification.Check
import TempoFollower.Gen.Funs

/-! # Scope

Proves `binds_finality`, `binds_boundary`, `retires_fallbacks`, `finality_after_boundary` of
`crates/consensus/src/finalization_verifier/formal/claims.rs`.

Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result

namespace tempo_verification_follower.formal.proofs

open claims

theorem binds_finality_true : claim% binds_finality := by
  rintro ⟨body, digest, epoch, certificate, registered, anchor, fallback⟩
  cases body <;> cases digest <;> cases epoch <;> cases registered <;>
    simp [binds_finality, environment.model.accept, rules.bind_block, rules.allows_fallback]
  all_goals split <;> simp_all
  all_goals split <;> simp_all

theorem binds_boundary_true : claim% binds_boundary := by
  rintro ⟨accepted, linked, height, last, next, claimed⟩
  cases accepted <;> cases linked <;>
    simp [binds_boundary, environment.model.install_boundary, rules.is_epoch_end, rules.binds_outcome]
  split <;> simp_all

theorem retires_fallbacks_true : claim% retires_fallbacks := by
  rintro ⟨fallback, scope, rotation⟩
  cases fallback <;> simp [retires_fallbacks, rules.retain_scope]
  omega

theorem finality_after_boundary_true : claim% finality_after_boundary := by
  rintro ⟨boundary, cert, epoch, body, digest, sig, fallback⟩
  obtain ⟨tip, linked, height, last, next, outcome⟩ := boundary
  cases tip <;> cases linked <;> cases epoch <;>
    simp [finality_after_boundary, environment.model.Boundary.installs, environment.model.install_boundary,
      rules.is_epoch_end, rules.binds_outcome, environment.model.accept, rules.bind_block,
      rules.allows_fallback] <;>
    split_ifs <;> simp_all

end tempo_verification_follower.formal.proofs

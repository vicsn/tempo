import CommonwareVerification.Check
import TempoFollower.Gen.Funs

open Aeneas Aeneas.Std Result

namespace tempo_verification_follower.claims

theorem binds_finality.holds : claim% binds_finality := by
  intro body digest epoch certificate registered anchor fallback
  cases body <;> cases digest <;> cases epoch <;> cases registered <;>
    simp [binds_finality, model.accept, rules.bind_block, rules.allows_fallback]
  all_goals split <;> simp_all
  all_goals split <;> simp_all

theorem binds_boundary.holds : claim% binds_boundary := by
  intro accepted linked height last next claimed
  cases accepted <;> cases linked <;>
    simp [binds_boundary, model.install_boundary, rules.is_epoch_end, rules.binds_outcome]
  split <;> simp_all

theorem retires_fallbacks.holds : claim% retires_fallbacks := by
  intro fallback scope rotation
  cases fallback <;> simp [retires_fallbacks, rules.retain_scope]
  omega

theorem finality_after_boundary.holds : claim% finality_after_boundary := by
  intro boundary cert epoch body digest sig fallback
  obtain ⟨tip, linked, height, last, next, outcome⟩ := boundary
  cases tip <;> cases linked <;> cases epoch <;>
    simp [finality_after_boundary, model.Boundary.installs, model.install_boundary,
      rules.is_epoch_end, rules.binds_outcome, model.accept, rules.bind_block,
      rules.allows_fallback] <;>
    split_ifs <;> simp_all

end tempo_verification_follower.claims

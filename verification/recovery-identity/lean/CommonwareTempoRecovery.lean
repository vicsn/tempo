import CommonwareVerification.Check
import CommonwareTempoRecovery.Gen.Funs

open Aeneas Aeneas.Std

namespace tempo_verification_recovery.claims

theorem delivered_execution_agrees.holds : claim% delivered_execution_agrees := by
  intro T I identity a b digest root a_checked b_checked digest_ok root_ok
  obtain ⟨ad, had⟩ := digest_ok identity a.execution
  obtain ⟨bd, hbd⟩ := digest_ok identity b.execution
  obtain ⟨ar, har⟩ := root_ok identity a.wire
  obtain ⟨br, hbr⟩ := root_ok identity b.wire
  by_cases ha : ad.val = digest.val <;> by_cases hb : bd.val = digest.val <;>
    simp [delivered_execution_agrees, model.accepts_whole, model.execution_collision,
      had, hbd, har, hbr, UScalar.eq_equiv, ha, hb]
  all_goals by_cases haRoot : ar.val = root.val <;> by_cases hbRoot : br.val = root.val <;>
    by_cases hExec : a.execution.val = b.execution.val <;>
    cases a_checked <;> cases b_checked <;> simp [haRoot, hbRoot, hExec]

theorem checked_wire_agrees.holds : claim% checked_wire_agrees := by
  intro T I identity a b digest root digest_ok root_ok
  obtain ⟨ad, had⟩ := digest_ok identity a.execution
  obtain ⟨bd, hbd⟩ := digest_ok identity b.execution
  obtain ⟨ar, har⟩ := root_ok identity a.wire
  obtain ⟨br, hbr⟩ := root_ok identity b.wire
  by_cases ha : ad.val = digest.val <;> by_cases hb : bd.val = digest.val <;>
    simp [checked_wire_agrees, model.accepts_whole, model.wire_collision,
      had, hbd, har, hbr, UScalar.eq_equiv, ha, hb]
  all_goals by_cases haRoot : ar.val = root.val <;> by_cases hbRoot : br.val = root.val <;>
    by_cases hWire : a.wire.val = b.wire.val <;> simp [haRoot, hbRoot, hWire]

theorem decoded_wire_is_retained.holds : claim% decoded_wire_is_retained := by
  intro unread received
  by_cases h : unread = 0#usize <;> simp [decoded_wire_is_retained, recovery.retain_wire, h]

end tempo_verification_recovery.claims

/--
info: checked the claims [checked_wire_agrees, decoded_wire_is_retained, delivered_execution_agrees]
of tempo_verification_recovery.claims
-/
#guard_msgs in
#check_claims tempo_verification_recovery.claims

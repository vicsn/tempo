import CommonwareVerification.Check
import CommonwareTempoRecovery.Gen.Funs

/-! # Identity

Proves `delivered_execution_agrees`, `checked_wire_agrees`, `decoded_wire_is_retained` of
`crates/consensus/src/consensus/block/formal/claims.rs`.

Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std

namespace tempo_verification_recovery.formal.proofs

open claims

theorem delivered_execution_agrees_true : claim% delivered_execution_agrees := by
  rintro T I identity ⟨a, b, digest, root, a_checked, b_checked⟩ digest_ok root_ok
  obtain ⟨ad, had⟩ := digest_ok identity a.execution
  obtain ⟨bd, hbd⟩ := digest_ok identity b.execution
  obtain ⟨ar, har⟩ := root_ok identity a.wire
  obtain ⟨br, hbr⟩ := root_ok identity b.wire
  by_cases ha : ad.val = digest.val <;> by_cases hb : bd.val = digest.val <;>
    simp [delivered_execution_agrees, environment.model.accepts_whole, claims.terms.execution_collision,
      had, hbd, har, hbr, UScalar.eq_equiv, ha, hb]
  all_goals by_cases haRoot : ar.val = root.val <;> by_cases hbRoot : br.val = root.val <;>
    by_cases hExec : a.execution.val = b.execution.val <;>
    cases a_checked <;> cases b_checked <;> simp [haRoot, hbRoot, hExec]

theorem checked_wire_agrees_true : claim% checked_wire_agrees := by
  rintro T I identity ⟨a, b, digest, root⟩ digest_ok root_ok
  obtain ⟨ad, had⟩ := digest_ok identity a.execution
  obtain ⟨bd, hbd⟩ := digest_ok identity b.execution
  obtain ⟨ar, har⟩ := root_ok identity a.wire
  obtain ⟨br, hbr⟩ := root_ok identity b.wire
  by_cases ha : ad.val = digest.val <;> by_cases hb : bd.val = digest.val <;>
    simp [checked_wire_agrees, environment.model.accepts_whole, claims.terms.wire_collision,
      had, hbd, har, hbr, UScalar.eq_equiv, ha, hb]
  all_goals by_cases haRoot : ar.val = root.val <;> by_cases hbRoot : br.val = root.val <;>
    by_cases hWire : a.wire.val = b.wire.val <;> simp [haRoot, hbRoot, hWire]

theorem decoded_wire_is_retained_true : claim% decoded_wire_is_retained := by
  rintro ⟨unread, received⟩
  by_cases h : unread = 0#usize <;> simp [decoded_wire_is_retained, recovery.retain_wire, h]

end tempo_verification_recovery.formal.proofs

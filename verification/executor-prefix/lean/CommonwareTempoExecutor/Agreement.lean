import CommonwareTempoExecutor.Acknowledgement
import CommonwareSimplex.CausalAncestry

/-! # Authenticated executor prefix

Proves acknowledgement agreement for paired deliveries selected from Commonware receipt histories.
Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result
open commonware_verification_simplex.formal.environment.model

namespace tempo_verification_executor

private theorem paired_delivery_agrees (t : formal.environment.model.delivery.Transcript)
    (rows : alloc.vec.Vec history.Round) :
    ∃ pair, formal.environment.model.delivery.paired_delivery t rows.deref = ok pair ∧
      ∀ a b, pair = some (a,b) → a = b := by
  obtain ⟨final, run⟩ := history.evaluate_at_total t.committee rows.deref t.floor t.payload t.delivery
  cases final with
  | none => exact ⟨none, by simp [formal.environment.model.delivery.paired_delivery, run], by simp⟩
  | some out =>
    obtain ⟨out, selected⟩ := out
    by_cases sl : out.left.sealed = true <;> by_cases sr : out.right.sealed = true
    · exact ⟨selected, by simp [formal.environment.model.delivery.paired_delivery, run, sl, sr],
        fun a b chosen => by
          exact history.evaluate_at_agreement t.committee rows.deref t.floor t.payload
            t.delivery out a b (by simpa only [chosen] using run) sl sr⟩
    all_goals
      exact ⟨none, by simp [formal.environment.model.delivery.paired_delivery, run, sl, sr], by simp⟩

namespace formal.claims.proofs

theorem authenticated_acknowledgements_agree_true : claim% authenticated_acknowledgements_agree := by
  intro T C c input proj anc
  obtain ⟨a, b, h, transcript, rows⟩ := input
  obtain ⟨pair, evaluated, agreement⟩ := paired_delivery_agrees transcript rows
  cases pair with
  | none => simp [authenticated_acknowledgements_agree, evaluated]
  | some pair =>
    obtain ⟨left, right⟩ := pair
    have equal : left = right := agreement left right rfl
    subst right
    by_cases al : a.finalized_payload = left
    · by_cases bl : b.finalized_payload = left
      · obtain ⟨leftRelease, ra, leftSpec⟩ := selected_release a h
        obtain ⟨rightRelease, rb, rightSpec⟩ := selected_release b h
        cases leftRelease with
        | none => simp [authenticated_acknowledgements_agree, evaluated, al, bl, ra]
        | some a' =>
          cases rightRelease with
          | none => simp [authenticated_acknowledgements_agree, evaluated, al, bl, ra, rb]
          | some b' =>
            obtain ⟨ha, _, pa⟩ := leftSpec a' rfl
            obtain ⟨hb, _, pb⟩ := rightSpec b' rfl
            have same : a'.finalized_payload = b'.finalized_payload := by
              rw [pa, pb, al, bl]
            simpa [authenticated_acknowledgements_agree, acknowledged_prefix_agreement,
              evaluated, al, bl, ra, rb, ha, hb, same] using
              acknowledged_prefix_agreement_true C c ⟨a', b', h⟩ proj anc
      · have diff : b.finalized_payload.val ≠ left.val :=
          fun eq => bl (UScalar.eq_of_val_eq eq)
        simp [authenticated_acknowledgements_agree, evaluated, al, diff]
    · have diff : a.finalized_payload.val ≠ left.val :=
        fun eq => al (UScalar.eq_of_val_eq eq)
      simp [authenticated_acknowledgements_agree, evaluated, diff]

end formal.claims.proofs
end tempo_verification_executor

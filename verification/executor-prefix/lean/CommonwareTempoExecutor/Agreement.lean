import CommonwareTempoExecutor.Acknowledgement
import CommonwareSimplex.CausalAncestry

/-! # Authenticated executor prefix

Proves acknowledgement agreement for paired deliveries selected from Commonware receipt histories.
Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result
open commonware_verification_simplex.formal.environment.model

namespace tempo_verification_executor

private theorem successful_bind {r : Result α} {f : α → Result β} {b : β}
    (h : (r >>= f) = ok b) : ∃ a, r = ok a ∧ f a = ok b := by
  cases r using Result.cases <;> simp_all

/-- The running equality bit records each pair of headers through the earlier seal. -/
private theorem equal_step (n : U32) (v : U64) (h next : history.History)
    (r : history.Round) (run : history.step n v h r = ok next) (eqn : next.equal = true) :
    h.equal = true ∧ (h.left.sealed = false → h.right.sealed = false →
      ∀ a b, r.left = some a → r.right = some b → a.header.payload = b.header.payload) := by
  unfold history.step at run
  obtain ⟨same, hs, run⟩ := successful_bind run
  obtain ⟨_, _, run⟩ := successful_bind run
  obtain ⟨_, _, run⟩ := successful_bind run
  obtain ⟨⟨_,_⟩, _, run⟩ := successful_bind run
  obtain ⟨_, _, run⟩ := successful_bind run
  obtain ⟨_, _, run⟩ := successful_bind run
  obtain ⟨sd, hd, run⟩ := successful_bind run
  obtain ⟨⟨_,_⟩, _, run⟩ := successful_bind run
  obtain ⟨_, _, run⟩ := successful_bind run
  obtain ⟨_, _, run⟩ := successful_bind run
  cases he : h.equal <;> simp [he] at run
  · cases run; contradiction
  · refine ⟨rfl, ?_⟩
    intro hl hr a b ha hb
    simp [hl, hr] at run
    cases run
    cases same <;> simp_all [history.same_header, core.option.Option.is_none]
    split_ifs at hs <;> simp_all

/-- Every retained pair comes from an unsealed row. Equality through that row
therefore authenticates the two payloads. -/
private theorem select_preserves (n : U32) (v : U64) (h next : history.History)
    (row : history.Round) (atDelivery : Bool) (prior selected : Option (U64 × U64))
    (run : history.step n v h row = ok next)
    (pick : formal.environment.model.delivery.select row h atDelivery prior = ok selected)
    (inv : h.equal = true → ∀ a b, prior = some (a,b) → a = b)
    (equal : next.equal = true) : ∀ a b, selected = some (a,b) → a = b := by
  obtain ⟨previous, agreement⟩ := equal_step n v h next row run equal
  intro a b selected_pair
  have existing := inv previous a b
  cases ch : atDelivery <;> cases hl : h.left.sealed <;> cases hr : h.right.sealed <;>
    simp [formal.environment.model.delivery.select, ch, hl, hr] at pick <;> grind

private theorem select_total (row : history.Round) (h : history.History)
    (atDelivery : Bool) (prior : Option (U64 × U64)) :
    ∃ selected, formal.environment.model.delivery.select row h atDelivery prior = ok selected := by
  cases atDelivery <;> cases hl : h.left.sealed <;> cases hr : h.right.sealed <;>
    cases rl : row.left <;> cases rr : row.right <;>
    simp [formal.environment.model.delivery.select, hl, hr, rl, rr]

private theorem evaluate_total (n : U32) (rows : alloc.vec.Vec history.Round) (floor payload : U64) :
    ∃ out, history.evaluate n (alloc.vec.Vec.deref rows) floor payload = ok out := by
  have verified := commonware_verification_simplex.formal.claims.proofs.causal_rotating_prefix_true ⟨n, rows, floor, payload⟩
  simp only [commonware_verification_simplex.formal.claims.causal_rotating_prefix] at verified
  generalize hr : history.evaluate n (alloc.vec.Vec.deref rows) floor payload = result at *
  cases result using Result.cases <;> simp_all

private theorem replay_loop_spec (t : formal.environment.model.delivery.Transcript) (rows : Slice history.Round) (h : history.History)
    (v : U64) (i : Usize) (prior : Option (U64 × U64))
    (final : Option history.History)
    (run : history.evaluate_loop t.committee rows h v i = ok final)
    (inv : h.equal = true → ∀ a b, prior = some (a,b) → a = b) :
    ∃ selected, formal.environment.model.delivery.replay_loop t.committee t.delivery rows h v i prior = ok (final.map (fun out => (out, selected))) ∧
      ∀ out, final = some out → out.equal = true →
        ∀ a b, selected = some (a,b) → a = b := by
  rw [history.evaluate_loop] at run
  rw [formal.environment.model.delivery.replay_loop]
  split at run
  next guard =>
    have lt : i.val < rows.length := guard
    cases ev : U64.checked_add v 1#u64 with
    | none =>
      have hv : final = none := by
        simpa [ev, lift, commonware_verification_simplex.core.option.Option.Insts.CoreOpsTry_traitTry.branch,
          commonware_verification_simplex.core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionNever.from_residual] using run.symm
      subst final
      exact ⟨none, by simp [guard, lift], by simp⟩
    | some nv =>
      simp [ev, lift, commonware_verification_simplex.core.option.Option.Insts.CoreOpsTry_traitTry.branch] at run
      obtain ⟨row, er, run⟩ := successful_bind run
      obtain ⟨next, step, run⟩ := successful_bind run
      obtain ⟨j, ej, run⟩ := successful_bind run
      obtain ⟨chosen, ep⟩ := select_total row h (decide (i = t.delivery)) prior
      have inv' := select_preserves t.committee nv h next row _ prior chosen step ep inv
      obtain ⟨selected, replay, agreement⟩ := replay_loop_spec t rows next nv j chosen final run inv'
      exact ⟨selected, by simp [guard, lift, er, ej, step, ep, replay], agreement⟩
  next guard =>
    have hv : final = some h := by simpa using run.symm
    subst final
    exact ⟨prior, by simp [guard], by intro out eq; cases eq; exact inv⟩
termination_by rows.length - i.val
decreasing_by
  have spec := Usize.add_spec (x := i) (y := 1#usize) (by scalar_tac)
  have inc : j.val = i.val + 1 := by simp_all
  simp only [Slice.length] at *
  scalar_tac

private theorem paired_delivery_agrees (t : formal.environment.model.delivery.Transcript) (rows : alloc.vec.Vec history.Round) :
    ∃ pair, formal.environment.model.delivery.paired_delivery t (alloc.vec.Vec.deref rows) = ok pair ∧
      ∀ a b, pair = some (a,b) → a = b := by
  obtain ⟨final, run⟩ := evaluate_total t.committee rows t.floor t.payload
  let head : history.Head := ⟨t.floor, t.payload, 0#u64, false, true⟩
  obtain ⟨selected, replay, agreement⟩ := replay_loop_spec t (alloc.vec.Vec.deref rows) ⟨head,head,true⟩
    t.floor 0#usize none final (by simpa [history.evaluate, head] using run) (by simp)
  cases final with
  | none => exact ⟨none, by simp [formal.environment.model.delivery.paired_delivery, formal.environment.model.delivery.replay, head, replay], by simp⟩
  | some out =>
    by_cases sl : out.left.sealed = true <;> by_cases sr : out.right.sealed = true
    · have verified := commonware_verification_simplex.formal.claims.proofs.causal_rotating_prefix_true ⟨t.committee, rows, t.floor, t.payload⟩
      have eqn : out.equal = true := by
        simp [commonware_verification_simplex.formal.claims.causal_rotating_prefix, run, sl, sr] at verified
        grind
      exact ⟨selected, by simp [formal.environment.model.delivery.paired_delivery, formal.environment.model.delivery.replay, head, replay, sl, sr],
        agreement out rfl eqn⟩
    all_goals
      exact ⟨none, by simp [formal.environment.model.delivery.paired_delivery, formal.environment.model.delivery.replay, head, replay, sl, sr], by simp⟩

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

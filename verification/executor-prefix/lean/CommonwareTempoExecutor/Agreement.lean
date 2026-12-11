import CommonwareTempoExecutor.Acknowledgement
import CommonwareSimplex.CausalAncestry

/-! # Authenticated executor prefix

Proves prefix comparability of independently observed logs against Commonware receipt histories.
Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result
open commonware_verification_simplex.formal.environment.model

namespace tempo_verification_executor

open formal.environment.model

private theorem output {r : Result α} {P : α → Prop} (h : WP.spec r P) :
    ∃ x, r = ok x ∧ P x := by
  cases r <;> simp_all

private theorem increment_index (index : Usize) (bound : index.val < Usize.max) :
    ∃ next, index + 1#usize = ok next ∧ next.val = index.val + 1 :=
  output (Usize.add_spec (x := index) (y := 1#usize) (by scalar_tac))

private theorem prefix_loop (left right : Slice output.AcknowledgedBlock)
    (index : Usize) (fuel : Nat) (budget : left.length - index.val ≤ fuel)
    (agreement : ∀ j a b, index.val ≤ j.val →
      left.index_usize j = ok a → right.index_usize j = ok b →
      a.height = b.height ∧ a.responses.disk_hash = b.responses.disk_hash) :
    output.prefix_comparable_loop left right index = ok true := by
  induction fuel generalizing index with
  | zero =>
    have beyond : ¬ index.val < left.length := by omega
    simp [output.prefix_comparable_loop, beyond]
  | succ fuel ih =>
    rw [output.prefix_comparable_loop]
    by_cases hl : index.val < left.length
    · by_cases hr : index.val < right.length
      · obtain ⟨a, readLeft, _⟩ := output (Slice.index_usize_spec left index hl)
        obtain ⟨b, readRight, _⟩ := output (Slice.index_usize_spec right index hr)
        obtain ⟨hh, hd⟩ := agreement index a b (Nat.le_refl _) readLeft readRight
        have bound : left.length ≤ Usize.max := Slice.length_ineq left
        obtain ⟨next, add, vn⟩ := increment_index index (by omega)
        have rest := ih next (by omega)
          (fun j x y after hj hy => agreement j x y (by omega) hj hy)
        simp [hl, hr, readLeft, readRight, hh, hd, add, rest]
      · simp [hl, hr]
    · simp [hl]

private theorem index_bound {T : Type _} (items : Slice T) (i : Usize) (item : T)
    (read : items.index_usize i = ok item) : i.val < items.length := by
  by_contra off
  simp [Slice.index_usize, getElem?_neg items.val i.val off] at read

private theorem output_bound_spec {T : Type _} (C : Chain T) (c : T)
    (entry : output.AcknowledgedBlock) (h payload observedAt : U64)
    (proj : ∀ (c : T) a, ∃ h, C.project c a = ok h)
    (anc : ∀ (c : T) d h, ∃ a, C.ancestor c d h = ok a) :
    ∃ accepted, output.AcknowledgedBlock.bound C entry c h payload observedAt = ok accepted ∧
      (accepted = true → entry.height = h ∧ ∃ proposed,
        C.project c payload = ok proposed ∧
        C.ancestor c proposed h = ok entry.responses.disk_hash) := by
  by_cases time : entry.released_at > observedAt
  · exact ⟨false, by simp [output.AcknowledgedBlock.bound, time], by simp⟩
  · by_cases hh : entry.height = h
    · by_cases hp : entry.responses.finalized_payload = payload
      · obtain ⟨release, ran, valid⟩ := selected_release entry.responses h
        cases release with
        | none => exact ⟨false, by simp [output.AcknowledgedBlock.bound, time, hh, hp, ran], by simp⟩
        | some chosen =>
          obtain ⟨released, disk, subject⟩ := valid chosen rfl
          have pending := (released_bounds chosen.release h released).2.2.2.2
          obtain ⟨hash, read⟩ := anc c chosen.release.persisted_digest h
          obtain ⟨proposed, projected⟩ := proj c payload
          obtain ⟨expected, ancestor⟩ := anc c proposed h
          have premise : chosen.finalized_payload = payload := subject.trans hp
          by_cases onDisk : chosen.disk_hash = hash
          · by_cases agrees : hash = expected
            · exact ⟨true, by simp [output.AcknowledgedBlock.bound, time, History.consistent, hh, hp, ran,
                pending, read, premise, projected, ancestor, onDisk, agrees],
                fun _ => ⟨hh, proposed, projected, by rw [ancestor, ← agrees, ← onDisk, disk]⟩⟩
            · exact ⟨false, by simp [output.AcknowledgedBlock.bound, time, History.consistent, hh, hp, ran,
                pending, read, premise, projected, ancestor, onDisk, agrees], by simp⟩
          · exact ⟨false, by simp [output.AcknowledgedBlock.bound, time, History.consistent, hh, hp, ran,
              pending, read, premise, projected, ancestor, onDisk], by simp⟩
      · exact ⟨false, by simp [output.AcknowledgedBlock.bound, time, hh,
          show entry.responses.finalized_payload.val ≠ payload.val from
            fun eq => hp (UScalar.eq_of_val_eq eq)], by simp⟩
    · exact ⟨false, by simp [output.AcknowledgedBlock.bound, time,
        show entry.height.val ≠ h.val from fun eq => hh (UScalar.eq_of_val_eq eq)], by simp⟩

private theorem bound_loop_spec {T : Type _} (C : Chain T) (c : T)
    (log : Slice output.AcknowledgedBlock) (blocks : Slice history.Output)
    (floor curr observedAt : U64) (index : Usize) (fuel : Nat)
    (size : log.length = blocks.length)
    (position : curr.val = floor.val + index.val)
    (budget : log.length - index.val ≤ fuel)
    (proj : ∀ (c : T) a, ∃ h, C.project c a = ok h)
    (anc : ∀ (c : T) d h, ∃ a, C.ancestor c d h = ok a) :
    ∃ accepted, output.bound_log_loop C c observedAt log blocks index curr = ok accepted ∧
      (accepted = true → ∀ j e block, index.val ≤ j.val →
        log.index_usize j = ok e → blocks.index_usize j = ok block →
        e.height.val = floor.val + j.val + 1 ∧
        ∃ proposed, C.project c block.payload = ok proposed ∧
          C.ancestor c proposed e.height = ok e.responses.disk_hash) := by
  induction fuel generalizing curr index with
  | zero =>
    have after : ¬ index.val < log.length := by omega
    refine ⟨true, by simp [output.bound_log_loop, after], ?_⟩
    intro _ j e block lower read _
    have inside := index_bound log j e read
    omega
  | succ fuel ih =>
    rw [output.bound_log_loop]
    by_cases inside : index.val < log.length
    · have rightInside : index.val < blocks.length := by omega
      have spec := U64.checked_add_bv_spec curr 1#u64
      cases increase : U64.checked_add curr 1#u64 with
      | none => exact ⟨false, by simp [inside, lift], by simp⟩
      | some next =>
        rw [increase] at spec
        have valNext : next.val = curr.val + 1 := by scalar_tac
        obtain ⟨e, read, _⟩ := output (Slice.index_usize_spec log index inside)
        obtain ⟨block, certified, _⟩ := output (Slice.index_usize_spec blocks index rightInside)
        obtain ⟨accepted, ran, good⟩ := output_bound_spec C c e next block.payload observedAt proj anc
        cases accepted
        · exact ⟨false, by simp [inside, lift, read, certified, ran], by simp⟩
        · have bound : log.length ≤ Usize.max := Slice.length_ineq log
          obtain ⟨j, inc, vj⟩ := increment_index index (by omega)
          obtain ⟨accepted, rest, later⟩ := ih next j (by omega) (by omega)
          refine ⟨accepted, by simp [inside, lift, read, certified, ran, inc, rest], ?_⟩
          intro yes k out candidate lower readOut readCandidate
          by_cases here : k = index
          · subst k
            have eqOut : out = e := Result.ok_injective (readOut.symm.trans read)
            have eqBlock : candidate = block := Result.ok_injective (readCandidate.symm.trans certified)
            subst out
            subst candidate
            obtain ⟨h, proposed, seen, got⟩ := good rfl
            exact ⟨by rw [h, valNext, position], proposed, seen, by rw [h, got]⟩
          · have diff : k.val ≠ index.val := fun eq => here (UScalar.eq_of_val_eq eq)
            exact later yes k out candidate (by omega) readOut readCandidate
    · refine ⟨true, by simp [inside], ?_⟩
      intro _ j e block lower read _
      have before := index_bound log j e read
      omega

private theorem bound_log_spec {T : Type _} (C : Chain T) (c : T) (floor observedAt : U64)
    (log : Slice output.AcknowledgedBlock) (blocks : Slice history.Output)
    (proj : ∀ (c : T) a, ∃ h, C.project c a = ok h)
    (anc : ∀ (c : T) d h, ∃ a, C.ancestor c d h = ok a) :
    ∃ accepted, output.bound_log C c floor observedAt log blocks = ok accepted ∧
      (accepted = true → log.length = blocks.length ∧
        ∀ j e block, log.index_usize j = ok e → blocks.index_usize j = ok block →
        e.height.val = floor.val + j.val + 1 ∧
        ∃ proposed, C.project c block.payload = ok proposed ∧
          C.ancestor c proposed e.height = ok e.responses.disk_hash) := by
  by_cases size : log.length = blocks.length
  · obtain ⟨truth, ran, valid⟩ := bound_loop_spec C c log blocks floor floor observedAt 0#usize
      log.length size (by simp) (by simp) proj anc
    exact ⟨truth, by simp [output.bound_log, size, ran],
      fun yes => ⟨size, fun j e b l r => valid yes j e b (by simp) l r⟩⟩
  · exact ⟨false, by simp [output.bound_log, size], by simp⟩

private theorem admitted_logs_agree {T : Type _} (C : Chain T) (c : T)
    (input : formal.claims.inputs.AuthenticatedAcknowledgementsAgree)
    (proj : ∀ (c : T) a, ∃ h, C.project c a = ok h)
    (anc : ∀ (c : T) d h, ∃ a, C.ancestor c d h = ok a)
    (ran : delivery.admitted input.transcript input.rows.deref input.left_consensus input.right_consensus = ok true)
    (leftAccepted : output.bound_log C c input.execution_floor input.left_consensus.«at»
      input.left.deref input.left_consensus.entries.deref = ok true)
    (rightAccepted : output.bound_log C c input.execution_floor input.right_consensus.«at»
      input.right.deref input.right_consensus.entries.deref = ok true)
    (index : Usize) (l r : output.AcknowledgedBlock)
    (leftRead : input.left.deref.index_usize index = ok l)
    (rightRead : input.right.deref.index_usize index = ok r) :
    l.height = r.height ∧ l.responses.disk_hash = r.responses.disk_hash := by
  unfold delivery.admitted at ran
  obtain ⟨_, leftRan, validLeft⟩ := bound_log_spec C c input.execution_floor input.left_consensus.«at»
    input.left.deref input.left_consensus.entries.deref proj anc
  obtain ⟨_, rightRan, validRight⟩ := bound_log_spec C c input.execution_floor input.right_consensus.«at»
    input.right.deref input.right_consensus.entries.deref proj anc
  obtain ⟨leftSize, leftSound⟩ := validLeft (Result.ok_injective (leftRan.symm.trans leftAccepted))
  obtain ⟨rightSize, rightSound⟩ := validRight (Result.ok_injective (rightRan.symm.trans rightAccepted))
  have leftBound : index.val < input.left_consensus.entries.deref.length := by
    rw [← leftSize]
    exact index_bound _ _ _ leftRead
  have rightBound : index.val < input.right_consensus.entries.deref.length := by
    rw [← rightSize]
    exact index_bound _ _ _ rightRead
  obtain ⟨lb, readLeft, leftElem⟩ := output
    (Slice.index_usize_spec input.left_consensus.entries.deref index leftBound)
  obtain ⟨rb, readRight, rightElem⟩ := output
    (Slice.index_usize_spec input.right_consensus.entries.deref index rightBound)
  have comparable := history.outputs_admitted_agreement input.transcript.committee
    input.rows.deref input.transcript.floor input.transcript.payload
    input.left_consensus input.right_consensus ran index.val
    (by simpa [alloc.vec.Vec.deref] using leftBound)
    (by simpa [alloc.vec.Vec.deref] using rightBound)
  have same : lb = rb := by
    rw [leftElem, rightElem]
    simpa [alloc.vec.Vec.deref] using comparable
  have sameRight := readRight.trans (congrArg Result.ok same.symm)
  obtain ⟨lh, pl, rl, al⟩ := leftSound index l lb leftRead readLeft
  obtain ⟨rh, pr, rr, ar⟩ := rightSound index r lb rightRead sameRight
  have hh : l.height = r.height := UScalar.eq_of_val_eq (lh.trans rh.symm)
  have hp : pl = pr := Result.ok_injective (rl.symm.trans rr)
  subst pr
  rw [hh] at al
  exact ⟨hh, Result.ok_injective (al.symm.trans ar)⟩

/-- A common deterministic projection from execution block identity to a list preserves
pairwise prefix consistency of admitted acknowledgement logs. -/
theorem projected_acknowledgements_agree {T α : Type _} (C : Chain T) (c : T)
    (input : formal.claims.inputs.AuthenticatedAcknowledgementsAgree)
    (proj : ∀ (c : T) a, ∃ h, C.project c a = ok h)
    (anc : ∀ (c : T) d h, ∃ a, C.ancestor c d h = ok a)
    (admitted : delivery.admitted input.transcript input.rows.deref input.left_consensus input.right_consensus = ok true)
    (leftAccepted : output.bound_log C c input.execution_floor input.left_consensus.«at»
      input.left.deref input.left_consensus.entries.deref = ok true)
    (rightAccepted : output.bound_log C c input.execution_floor input.right_consensus.«at»
      input.right.deref input.right_consensus.entries.deref = ok true)
    (project : U64 × U64 → List α) :
    let identity := fun e : output.AcknowledgedBlock => (e.height, e.responses.disk_hash)
    let left := input.left.deref.val.flatMap (project ∘ identity)
    let right := input.right.deref.val.flatMap (project ∘ identity)
    left <+: right ∨ right <+: left := by
  let identity := fun e : output.AcknowledgedBlock => (e.height, e.responses.disk_hash)
  let left := input.left.deref
  let right := input.right.deref
  have agree (k : Nat) (hl : k < left.length) (hr : k < right.length) :
      identity left.val[k] = identity right.val[k] := by
    have bound := Slice.length_ineq left
    let j := Usize.ofNatCore k (by scalar_tac)
    have atJ : j.val = k := Usize.ofNatCore_val_eq _
    obtain ⟨l, lRead, lElem⟩ := output (Slice.index_usize_spec left j (by simpa [atJ] using hl))
    obtain ⟨r, rRead, rElem⟩ := output (Slice.index_usize_spec right j (by simpa [atJ] using hr))
    obtain ⟨height, hash⟩ := admitted_logs_agree C c input proj anc admitted leftAccepted rightAccepted j l r lRead rRead
    have same : identity l = identity r := Prod.ext height hash
    rw [lElem, rElem] at same
    simpa [atJ] using same
  have preserves (a b : List (U64 × U64)) (h : a <+: b) : a.flatMap project <+: b.flatMap project := by
    obtain ⟨tail, rfl⟩ := h
    exact ⟨tail.flatMap project, by rw [List.flatMap_append]⟩
  have either : left.val.map identity <+: right.val.map identity ∨
      right.val.map identity <+: left.val.map identity := by
    by_cases order : left.length ≤ right.length
    · left
      refine List.prefix_iff_getElem.mpr ⟨by simpa [Slice.length] using order, ?_⟩
      intro k hk
      simp only [List.getElem_map]
      have inside : k < left.length := by simpa [Slice.length] using hk
      exact agree k inside (by omega)
    · right
      refine List.prefix_iff_getElem.mpr ⟨by simp [Slice.length] at order ⊢; omega, ?_⟩
      intro k hk
      simp only [List.getElem_map]
      have inside : k < right.length := by simpa [Slice.length] using hk
      exact (agree k (by omega) inside).symm
  simpa [List.flatMap_map, Function.comp_def] using either.imp (preserves _ _) (preserves _ _)

namespace formal.claims.proofs

theorem authenticated_acknowledgements_agree_true : claim% authenticated_acknowledgements_agree := by
  intro T C c input proj anc
  unfold authenticated_acknowledgements_agree
  obtain ⟨admitted, ran⟩ := history.outputs_admitted_total input.transcript.committee
    input.rows.deref input.transcript.floor input.transcript.payload
    input.left_consensus input.right_consensus
  cases admitted
  · simp [delivery.admitted, ran]
  · obtain ⟨left, runLeft, _⟩ := bound_log_spec C c input.execution_floor input.left_consensus.«at»
      input.left.deref input.left_consensus.entries.deref proj anc
    cases left
    · simp [delivery.admitted, ran, runLeft]
    · obtain ⟨right, runRight, _⟩ := bound_log_spec C c input.execution_floor input.right_consensus.«at»
        input.right.deref input.right_consensus.entries.deref proj anc
      cases right
      · simp [delivery.admitted, ran, runLeft, runRight]
      · have proof : output.prefix_comparable input.left.deref input.right.deref = ok true := by
          apply prefix_loop _ _ _ _ (Nat.le_refl _)
          intro index l r _ leftRead rightRead
          exact admitted_logs_agree C c input proj anc (by simpa [delivery.admitted] using ran) runLeft runRight index l r leftRead rightRead
        simpa [delivery.admitted, ran, runLeft, runRight] using proof

end formal.claims.proofs
end tempo_verification_executor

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

open environment.commonware environment.model

private theorem accepts_whole_spec {T : Type _} (I : Identity T) (identity : T)
    (a : Response) (commitment : Commitment) (trusted : Bool)
    (d r : U64) (hd : I.digest identity a.execution = .ok d)
    (hr : I.root identity a.config a.wire = .ok r) :
    accepts_whole I identity a (if trusted then .Trusted commitment else .Untrusted commitment) =
      .ok (decide (a.config.val = commitment.config.val ∧ d.val = commitment.block.val ∧
        a.context.val = commitment.context.val ∧ (trusted = true ∨ r.val = commitment.root.val))) := by
  cases trusted <;>
    by_cases hConfig : a.config.val = commitment.config.val <;>
    by_cases hDigest : d.val = commitment.block.val <;>
    by_cases hContext : a.context.val = commitment.context.val <;>
    by_cases hRoot : r.val = commitment.root.val <;>
    simp [accepts_whole, decisions.from_decoded, Commitment.Insts.CoreCmpPartialEqCommitment.eq,
      core.cmp.PartialEq.ne.trait_default, core.cmp.PartialEq.ne.default, hd, hr,
      UScalar.eq_equiv, hConfig, hDigest, hContext, hRoot]

private theorem result_of {r : Result α} {P : α → Prop} (h : r ⦃ v => P v ⦄) :
    ∃ x, r = .ok x ∧ P x := by cases r <;> simp_all

def authorizesRootReuse : Annotation → Prop
  | .Certified | .Finalized _ => True
  | _ => False

private theorem scan_spec (annotations : Slice Annotation) (i : Usize) :
    ∃ trusted, decisions.authenticates_commitment_loop annotations i = .ok trusted ∧
      (trusted = true ↔ ∃ j a, i.val ≤ j.val ∧ annotations.index_usize j = .ok a ∧
        authorizesRootReuse a) := by
  rw [decisions.authenticates_commitment_loop]
  split
  next h =>
    obtain ⟨a, ha, read_value⟩ := result_of (Slice.index_usize_spec annotations i h)
    clear read_value
    have lt : i.val < annotations.length := h
    obtain ⟨j, hj, jv⟩ := result_of (Usize.add_spec (x := i) (y := 1#usize) (by scalar_tac))
    change j.val = i.val + 1 at jv
    by_cases valid : authorizesRootReuse a
    · refine ⟨true, ?_, fun _ => ⟨i, a, le_rfl, ha, valid⟩, fun _ => rfl⟩
      rw [ha]
      cases a <;> simp_all [authorizesRootReuse]
    · obtain ⟨trusted, ht, ih⟩ := scan_spec annotations j
      refine ⟨trusted, ?_, ?_⟩
      · rw [ha]
        cases a <;> simp_all [authorizesRootReuse]
      · rw [ih]
        constructor
        · rintro ⟨k, b, hk, read, hb⟩
          exact ⟨k, b, by omega, read, hb⟩
        · rintro ⟨k, b, hk, read, hb⟩
          refine ⟨k, b, ?_, read, hb⟩
          by_contra lower
          have same : i = k := UScalar.eq_of_val_eq (by omega)
          subst k
          have eqn := Result.ok_injective (ha.symm.trans read)
          exact valid (by simpa [eqn] using hb)
  next h =>
    refine ⟨false, rfl, fun impossible => False.elim (by cases impossible), ?_⟩
    rintro ⟨j, a, lower, read, _⟩
    have none : ¬ j.val < annotations.length := by scalar_tac
    simp [Slice.index_usize, none] at read
termination_by annotations.length - i.val
decreasing_by all_goals simp only [Slice.length] at *; scalar_tac

/-- Root reuse requires a certifying or finalizing subscriber in the actual input list. -/
theorem expected_commitment_has_authorizing_subscriber (annotations : Slice Annotation) (commitment : Commitment) :
    ∃ trusted, decisions.expected_commitment annotations commitment =
      .ok (if trusted then .Trusted commitment else .Untrusted commitment) ∧
      (trusted = true ↔ ∃ j a, annotations.index_usize j = .ok a ∧ authorizesRootReuse a) := by
  obtain ⟨trusted, run, spec⟩ := scan_spec annotations 0#usize
  refine ⟨trusted, ?_, by simpa using spec⟩
  cases trusted <;> simp [decisions.expected_commitment, decisions.authenticates_commitment, run]

theorem delivered_execution_agrees_true : claim% delivered_execution_agrees := by
  rintro T I identity ⟨a, b, commitment, aAnnotations, bAnnotations⟩ digest_ok root_ok
  obtain ⟨ad, had⟩ := digest_ok identity a.execution
  obtain ⟨bd, hbd⟩ := digest_ok identity b.execution
  obtain ⟨ar, har⟩ := root_ok identity a.config a.wire
  obtain ⟨br, hbr⟩ := root_ok identity b.config b.wire
  obtain ⟨aTrusted, ea, _⟩ := expected_commitment_has_authorizing_subscriber (alloc.vec.Vec.deref aAnnotations) commitment
  obtain ⟨bTrusted, eb, _⟩ := expected_commitment_has_authorizing_subscriber (alloc.vec.Vec.deref bAnnotations) commitment
  have aa := accepts_whole_spec I identity a commitment aTrusted ad ar had har
  have ab := accepts_whole_spec I identity b commitment bTrusted bd br hbd hbr
  simp [delivered_execution_agrees, ea, eb, aa, ab]
  by_cases h : a.execution.val = b.execution.val
  · simp [h]
  · simp [claims.terms.execution_collision, UScalar.eq_equiv, h, had, hbd]
    omega

theorem checked_wire_agrees_true : claim% checked_wire_agrees := by
  rintro T I identity ⟨a, b, commitment⟩ digest_ok root_ok
  obtain ⟨ad, had⟩ := digest_ok identity a.execution
  obtain ⟨bd, hbd⟩ := digest_ok identity b.execution
  obtain ⟨ar, har⟩ := root_ok identity a.config a.wire
  obtain ⟨br, hbr⟩ := root_ok identity b.config b.wire
  have sa := accepts_whole_spec I identity a commitment false ad ar had har
  have sb := accepts_whole_spec I identity b commitment false bd br hbd hbr
  simp only [Bool.false_eq_true, false_or, ite_false] at sa sb
  simp only [checked_wire_agrees, sa, sb]
  by_cases h : a.wire.val = b.wire.val
  · simp [UScalar.eq_equiv, h]
  · have ac : a.config.val = commitment.config.val → a.config = commitment.config :=
      UScalar.eq_of_val_eq
    have bc : b.config.val = commitment.config.val → b.config = commitment.config :=
      UScalar.eq_of_val_eq
    simp [claims.terms.wire_collision, UScalar.eq_equiv, h]
    intro ca _ _ ra cb _ _ rb
    have har' : I.root identity commitment.config a.wire = .ok ar := by rwa [← ac ca]
    have hbr' : I.root identity commitment.config b.wire = .ok br := by rwa [← bc cb]
    simp [har', hbr']
    omega

theorem decoded_wire_is_retained_true : claim% decoded_wire_is_retained := by
  rintro ⟨unread, received⟩
  by_cases h : unread = 0#usize <;> simp [decoded_wire_is_retained, recovery.retain_wire, h]

end tempo_verification_recovery.formal.proofs

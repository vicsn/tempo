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

private theorem expected_spec (annotation : Annotation) (commitment : Commitment) :
    decisions.expected_commitment annotation commitment =
      .ok (if (match annotation with | .Untrusted => false | _ => true) then
        .Trusted commitment else .Untrusted commitment) := by
  cases annotation <;> simp [decisions.expected_commitment, decisions.authenticates_commitment]

theorem delivered_execution_agrees_true : claim% delivered_execution_agrees := by
  rintro T I identity ⟨a, b, commitment, aAnnotation, bAnnotation⟩ digest_ok root_ok
  obtain ⟨ad, had⟩ := digest_ok identity a.execution
  obtain ⟨bd, hbd⟩ := digest_ok identity b.execution
  obtain ⟨ar, har⟩ := root_ok identity a.config a.wire
  obtain ⟨br, hbr⟩ := root_ok identity b.config b.wire
  have aa := accepts_whole_spec I identity a commitment
    (match aAnnotation with | .Untrusted => false | _ => true) ad ar had har
  have ab := accepts_whole_spec I identity b commitment
    (match bAnnotation with | .Untrusted => false | _ => true) bd br hbd hbr
  simp [delivered_execution_agrees, expected_spec, aa, ab]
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

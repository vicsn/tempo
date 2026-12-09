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
    (a : Response) (commitment : Commitment) (annotation : Annotation)
    (d r : U64) (hd : I.digest identity a.execution = .ok d)
    (hr : I.root identity a.wire = .ok r) :
    accepts_whole I identity a commitment annotation =
      .ok (decide (a.config.val = commitment.config.val ∧ d.val = commitment.block.val ∧
        a.context.val = commitment.context.val ∧
        ((match annotation with
          | .Untrusted => false
          | _ => true) = true ∨ r.val = commitment.root.val))) := by
  cases annotation <;>
    by_cases hConfig : a.config.val = commitment.config.val <;>
    by_cases hDigest : d.val = commitment.block.val <;>
    by_cases hContext : a.context.val = commitment.context.val <;>
    by_cases hRoot : r.val = commitment.root.val <;>
    simp [accepts_whole, decisions.expected_commitment, decisions.authenticates_commitment,
      decisions.from_decoded, Commitment.Insts.CoreCmpPartialEqCommitment.eq,
      core.cmp.PartialEq.ne.trait_default, core.cmp.PartialEq.ne.default, hd, hr, UScalar.eq_equiv, hConfig, hDigest,
      hContext, hRoot]

theorem delivered_execution_agrees_true : claim% delivered_execution_agrees := by
  rintro T I identity ⟨a, b, digest, root, context, config, aAnnotation, bAnnotation⟩ digest_ok root_ok
  obtain ⟨ad, had⟩ := digest_ok identity a.execution
  obtain ⟨bd, hbd⟩ := digest_ok identity b.execution
  obtain ⟨ar, har⟩ := root_ok identity a.wire
  obtain ⟨br, hbr⟩ := root_ok identity b.wire
  simp only [delivered_execution_agrees, accepts_whole_spec I identity _ _ _ ad ar had har,
    accepts_whole_spec I identity _ _ _ bd br hbd hbr]
  by_cases h : a.execution.val = b.execution.val
  · simp [UScalar.eq_equiv, h]
  · simp [claims.terms.execution_collision, UScalar.eq_equiv, h, had, hbd]
    omega

theorem checked_wire_agrees_true : claim% checked_wire_agrees := by
  rintro T I identity ⟨a, b, digest, root, context, config⟩ digest_ok root_ok
  obtain ⟨ad, had⟩ := digest_ok identity a.execution
  obtain ⟨bd, hbd⟩ := digest_ok identity b.execution
  obtain ⟨ar, har⟩ := root_ok identity a.wire
  obtain ⟨br, hbr⟩ := root_ok identity b.wire
  simp only [checked_wire_agrees, accepts_whole_spec I identity _ _ _ ad ar had har,
    accepts_whole_spec I identity _ _ _ bd br hbd hbr]
  by_cases h : a.wire.val = b.wire.val
  · simp [UScalar.eq_equiv, h]
  · simp [claims.terms.wire_collision, UScalar.eq_equiv, h, har, hbr]
    omega

theorem decoded_wire_is_retained_true : claim% decoded_wire_is_retained := by
  rintro ⟨unread, received⟩
  by_cases h : unread = 0#usize <;> simp [decoded_wire_is_retained, recovery.retain_wire, h]

end tempo_verification_recovery.formal.proofs

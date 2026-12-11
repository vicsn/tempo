import CommonwareVerification.Check
import TempoParentBinding.Gen.Funs
import TempoParentBinding.Release

/-! # Binding

Proves `decoded_parent_digest_matches`, `accepted_parent_is_selected`, `fresh_finality_binds_parent`, `quorums_include_honest_votes` of
`crates/consensus/src/consensus/coded/formal/claims.rs`.

Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result

namespace tempo_parent_binding.formal

noncomputable section

local instance : DecidableEq environment.model.Commitment := Classical.decEq _
local instance : DecidableEq environment.model.Context := Classical.decEq _

namespace proofs

open claims

private theorem commitmentEq (a b : environment.model.Commitment) :
    environment.model.Commitment.Insts.CoreCmpPartialEqCommitment.eq a b = ok (decide (a = b)) := by
  cases a
  cases b
  simp [environment.model.Commitment.Insts.CoreCmpPartialEqCommitment.eq, environment.model.Commitment.mk.injEq]
  split_ifs <;> simp_all

private theorem same_commitment_spec (a b : environment.model.Commitment) :
    claims.terms.same_commitment a b = ok (decide (a = b)) := by
  cases a
  cases b
  simp [claims.terms.same_commitment, environment.model.Commitment.mk.injEq]
  split_ifs <;> simp_all

theorem decoded_parent_digest_matches_true : claim% decoded_parent_digest_matches := by
  rintro ⟨execution, committed⟩
  simp [decoded_parent_digest_matches, parent_binding.execution_parent_matches, liftFun2]

theorem accepted_parent_is_selected_true : claim% accepted_parent_is_selected := by
  rintro ⟨⟨ev, ec⟩, ⟨sv, sc⟩, execution⟩
  simp [accepted_parent_is_selected, parent_binding.parent_matches,
    parent_binding.execution_parent_matches,
    commitmentEq, same_commitment_spec, liftFun2]
  split_ifs <;> simp_all

open environment.model environment.commonware

private theorem contextEq (a b : Context) :
    Context.Insts.CoreCmpPartialEqContext.eq a b = ok (decide (a = b)) := by
  obtain ⟨s₁, e₁, v₁, p₁⟩ := a
  obtain ⟨s₂, e₂, v₂, p₂⟩ := b
  simp [Context.Insts.CoreCmpPartialEqContext.eq, commitmentEq, Context.mk.injEq]
  split_ifs <;> simp_all

private theorem verify_proposal_spec (payload parent : Commitment) (config tag : U64) :
    decisions.verify_proposal payload parent config tag =
      ok (if payload.config ≠ config then .Err .CodingConfig
        else if payload = parent then .Ok true
        else if payload.context ≠ tag then .Err .ContextDigest
        else .Ok false) := by
  by_cases hc : payload.config.val = config.val <;>
  by_cases hp : payload = parent <;>
  by_cases ht : payload.context.val = tag.val <;>
    simp_all [decisions.verify_proposal, decisions.validate_proposal, commitmentEq,
      Commitment.impl.config, Commitment.impl.context, UScalar.eq_equiv]

private theorem app (candidate : Reconstruction) (context : Context)
    (advertised : Commitment) (tag : U64) :
    environment.harness.application_accepts candidate context advertised tag =
      ok (decide (candidate.commitment = advertised ∧ candidate.fetched_parent = context.parent.2 ∧
        candidate.mapped_epoch = some context.epoch ∧
        candidate.execution_parent = context.parent.2.block ∧
        U64.checked_sub candidate.height 1#u64 = some candidate.parent_height ∧
        advertised.context = tag ∧ candidate.context = context)) := by
  obtain ⟨slot, epoch, view, parent⟩ := context
  by_cases hc : candidate.commitment = advertised
  · by_cases hp : candidate.fetched_parent = parent
    · by_cases hEpoch : candidate.mapped_epoch = some epoch
      · by_cases hExec : candidate.execution_parent = parent.block
        · by_cases hHeight : U64.checked_sub candidate.height 1#u64 = some candidate.parent_height
          · by_cases hTag : advertised.context = tag
            · by_cases hContext : candidate.context = ⟨slot, epoch, (view, parent)⟩
              · simp_all [environment.harness.application_accepts, decisions.validate_block, UScalar.eq_equiv,
                  commitmentEq, contextEq, Commitment.impl.context, lift, parent_binding.parent_matches,
                  parent_binding.execution_parent_matches, liftFun2]
              · simp_all [environment.harness.application_accepts, decisions.validate_block, UScalar.eq_equiv,
                  commitmentEq, contextEq, Commitment.impl.context, lift]
            · simp_all [environment.harness.application_accepts, decisions.validate_block, UScalar.eq_equiv,
                commitmentEq, Commitment.impl.context, lift]
          · cases hPrevious : U64.checked_sub candidate.height 1#u64 <;>
              simp_all [environment.harness.application_accepts, decisions.validate_block, UScalar.eq_equiv,
                commitmentEq, lift]
        · simp_all [environment.harness.application_accepts, decisions.validate_block, UScalar.eq_equiv, commitmentEq]
      · cases hMapped : candidate.mapped_epoch <;>
          simp_all [environment.harness.application_accepts, decisions.validate_block, UScalar.eq_equiv, commitmentEq]
    · simp_all [environment.harness.application_accepts, decisions.validate_block, UScalar.eq_equiv, commitmentEq]
  · simp_all [environment.harness.application_accepts, decisions.validate_block, UScalar.eq_equiv, commitmentEq]

theorem fresh_finality_binds_parent_true : claim% fresh_finality_binds_parent := by
  rintro H Hash hash ⟨advertised, config, candidate, selected, fallback, quorum⟩ hHash
  obtain ⟨selectedTag, hSelected⟩ := hHash hash selected
  obtain ⟨embeddedTag, hEmbedded⟩ := hHash hash candidate.context
  obtain ⟨slot, epoch, view, parent⟩ := selected
  obtain ⟨commitment, ⟨embeddedSlot, embeddedEpoch, embeddedView, embeddedParent⟩,
    execution, height, parentHeight, mappedEpoch, fetched⟩ := candidate
  unfold fresh_finality_binds_parent
  by_cases hn : quorum.notarize ≤ quorum.fault_bound
  · simp [hn]
  by_cases hf : quorum.finalize ≤ quorum.fault_bound
  · simp [hn, hf]
  by_cases hConfig : advertised.config.val = config.val
  · by_cases hParent : advertised = parent
    · simp_all [verify_proposal_spec, UScalar.eq_equiv]
    · by_cases hTag : advertised.context.val = selectedTag.val
      · by_cases hView : embeddedView.val = view.val <;> by_cases hp : embeddedParent = parent <;>
          cases fallback <;>
          simp_all [verify_proposal_spec, app, claims.terms.binds_or_collides, same_commitment_spec,
            UScalar.eq_equiv]
      · simp [hn, hf, hSelected, hEmbedded, verify_proposal_spec, UScalar.eq_equiv, hConfig, hParent, hTag]
  · simp [hn, hf, hSelected, hEmbedded, verify_proposal_spec, hConfig]

open commonware_consensus commonware_consensus.marshal.application TempoParentBinding.Release

private def observedLast (last : Option U64) : types.Epocher Unit where
  corecloneCloneInst := { clone := fun () => ok () }
  containing := fun _ _ => ok none
  first := fun _ _ => ok none
  last := fun _ _ => ok last

private theorem verify_boundary_spec (height : U64) (last : Option U64) :
    decisions.is_valid_reproposal_at_verify height last = ok (decide (last = some height)) := by
  rw [← verify_reproposal_boundary (observedLast last) () height 0#u64 last rfl]
  cases last <;>
    simp [decisions.is_valid_reproposal_at_verify, decisions.is_at_epoch_boundary,
      validation.is_valid_reproposal_at_verify, validation.is_at_epoch_boundary, observedLast,
      core.option.Option.is_some_and,
      validation.is_at_epoch_boundary.closure.Insts.CoreOpsFunctionFnOnceTupleHeightBool.call_once,
      types.Height.Insts.CoreCmpPartialEqHeight.eq, UScalar.eq_equiv]
  split_ifs <;> simp_all

private theorem inferred_reproposal_spec (height : U64) (last : Option U64)
    (embeddedEpoch embeddedView certifyEpoch certifyView : U64) :
    decisions.is_inferred_reproposal_at_certify height last embeddedEpoch embeddedView
      certifyEpoch certifyView =
      ok (decide (embeddedEpoch = certifyEpoch ∧ embeddedView < certifyView ∧ last = some height)) := by
  have release := inferred_reproposal_boundary (observedLast last) () height
    ⟨embeddedEpoch, embeddedView⟩ ⟨certifyEpoch, certifyView⟩ last rfl
  have same : decisions.is_inferred_reproposal_at_certify height last embeddedEpoch embeddedView
        certifyEpoch certifyView =
      validation.is_inferred_reproposal_at_certify (observedLast last) () height
        ⟨embeddedEpoch, embeddedView⟩ ⟨certifyEpoch, certifyView⟩ := by
    clear release
    have boundary := last_height_eq (observedLast last) () height embeddedEpoch last rfl
    cases last <;>
      simp [validation.is_inferred_reproposal_at_certify,
        types.Round.impl.epoch, types.Round.impl.view, boundary, gt_view,
        types.Epoch.Insts.CoreCmpPartialEqEpoch.eq, decisions.is_inferred_reproposal_at_certify,
        decisions.is_at_epoch_boundary, UScalar.eq_equiv, eq_comm]
    all_goals split_ifs <;> simp_all
  rw [same, release]
  simp [and_comm, and_left_comm, eq_comm]

/-- Lifts the independent typed equality in the routing claim to the actual packed comparator,
given the representation correspondence for these two decoded values. -/
theorem reproposal_packed_equality_matches {B C H : Type}
    (input : claims.inputs.ReproposalRouting) (a b : types.coding.Commitment B C H)
    (packed_fields : a.1.val = b.1.val ↔ input.payload = input.parent) :
    types.coding.Commitment.Insts.CoreCmpPartialEqCommitment.eq a b
      ⦃ equal => claims.terms.same_commitment input.payload input.parent = ok equal ⦄ := by
  apply Aeneas.Std.WP.spec_mono (packed_commitment_eq a b)
  intro equal hEqual
  cases equal <;> simp_all [same_commitment_spec]

/-- The released comparator and epoch predicate satisfy the verify arm of the routing
claim. The config labels must represent the released payload and active configs. -/
theorem released_verify_routing {B C H T : Type} (input : claims.inputs.ReproposalRouting)
    (a b : types.coding.Commitment B C H)
    (packed_fields : a.1.val = b.1.val ↔ input.payload = input.parent)
    (ops : types.Epocher T) (s : T) (epoch : types.Epoch)
    (observe : ops.last s epoch = ok input.last_in_verify_epoch) :
    (do
      let equal ← types.coding.Commitment.Insts.CoreCmpPartialEqCommitment.eq a b
      let boundary ← validation.is_valid_reproposal_at_verify ops s input.block_height epoch
      ok (equal && decide (input.payload.config = input.active_config) && boundary))
      ⦃ eligible => eligible ↔ input.payload = input.parent ∧
        input.payload.config = input.active_config ∧
        input.last_in_verify_epoch = some input.block_height ⦄ := by
  apply Aeneas.Std.WP.spec_bind (reproposal_packed_equality_matches input a b packed_fields)
  intro equal hEqual
  rw [verify_reproposal_boundary ops s input.block_height epoch input.last_in_verify_epoch observe]
  cases equal <;> simp_all [same_commitment_spec]

set_option maxHeartbeats 800000 in
theorem reproposal_routing_true : claim% reproposal_routing := by
  rintro ⟨payload, parent, config, tag, height, verifyLast, embeddedLast, epoch, view,
    certifyEpoch, certifyView⟩
  by_cases hConfig : payload.config.val = config.val <;>
    by_cases hParent : payload = parent <;>
    by_cases hTag : payload.context.val = tag.val <;>
    cases verifyLast <;> cases embeddedLast <;>
    simp_all [reproposal_routing, verify_proposal_spec, same_commitment_spec, UScalar.eq_equiv,
      verify_boundary_spec, inferred_reproposal_spec] <;>
    (repeat' (split_ifs <;> simp_all))

theorem quorums_include_honest_votes_true : claim% quorums_include_honest_votes := by
  rintro ⟨quorum, notarizeByzantine, finalizeByzantine⟩
  unfold quorums_include_honest_votes
  split_ifs <;> simp_all <;> omega

end proofs

end

end tempo_parent_binding.formal

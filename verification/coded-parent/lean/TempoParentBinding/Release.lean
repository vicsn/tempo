import TempoParentBinding.Gen.Release.Funs

/-! Properties of the Marshal functions extracted directly from the locked Commonware release. -/

open Aeneas Aeneas.Std Aeneas.Std.WP
open commonware_consensus commonware_consensus.marshal.application

namespace TempoParentBinding.Release

theorem last_height_eq {T : Type} (ops : types.Epocher T) (s : T)
    (h : types.Height) (e : types.Epoch) (last : Option types.Height)
    (observe : ops.last s e = .ok last) :
    validation.is_at_epoch_boundary ops s h e = .ok (decide (last = some h)) := by
  cases last <;>
    simp [validation.is_at_epoch_boundary, observe, core.option.Option.is_some_and,
      validation.is_at_epoch_boundary.closure.Insts.CoreOpsFunctionFnOnceTupleHeightBool.call_once,
      types.Height.Insts.CoreCmpPartialEqHeight.eq]

theorem verify_reproposal_boundary {T : Type} (ops : types.Epocher T) (s : T)
    (h : types.Height) (e : types.Epoch) (last : Option types.Height)
    (observe : ops.last s e = .ok last) :
    validation.is_valid_reproposal_at_verify ops s h e = .ok (decide (last = some h)) :=
  last_height_eq ops s h e last observe

theorem gt_view (a b : types.View) :
    core.cmp.PartialOrd.gt.trait_default types.View.Insts.CoreCmpPartialOrdView a b =
      .ok (decide (b.val < a.val)) := by
  simp [core.cmp.PartialOrd.gt.trait_default, core.cmp.PartialOrd.gt.default,
    core.cmp.PartialOrd.gt_body, types.View.Insts.CoreCmpPartialOrdView.partial_cmp,
    types.View.Insts.CoreCmpOrd.cmp, core.cmp.impls.OrdU64.cmp]
  exact Nat.compare_eq_gt

theorem inferred_reproposal_boundary {T : Type} (ops : types.Epocher T) (s : T)
    (h : types.Height) (embedded certify : types.Round) (last : Option types.Height)
    (observe : ops.last s embedded.epoch = .ok last) :
    validation.is_inferred_reproposal_at_certify ops s h embedded certify =
      .ok (decide (last = some h ∧ embedded.view.val < certify.view.val ∧
        certify.epoch = embedded.epoch)) := by
  simp [validation.is_inferred_reproposal_at_certify, types.Round.impl.epoch, types.Round.impl.view,
    last_height_eq ops s h embedded.epoch last observe, gt_view,
    types.Epoch.Insts.CoreCmpPartialEqEpoch.eq]
  split_ifs <;> simp_all

theorem packed_commitment_eq {B C H : Type} (a b : types.coding.Commitment B C H) :
    types.coding.Commitment.Insts.CoreCmpPartialEqCommitment.eq a b
      ⦃ eq => eq ↔ a.1.val = b.1.val ⦄ := by
  obtain ⟨a, _⟩ := a
  obtain ⟨b, _⟩ := b
  have byte_ne (x y : U8) :
      core.cmp.PartialEqU8.ne x y ⦃ ne => ne ↔ x ≠ y ⦄ := by
    change (Result.ok (decide (x ≠ y))) ⦃ _ ⦄
    simp
  have spec := core.slice.cmp.PartialEqSlice.eq_homo_spec _ a.to_slice b.to_slice byte_ne
  simpa [types.coding.Commitment.Insts.CoreCmpPartialEqCommitment.eq,
    core.array.equality.PartialEqArray.eq, core.slice.cmp.PartialEqSlice.eq, Slice.eq_iff,
    Aeneas.Std.Array.length] using spec

end TempoParentBinding.Release

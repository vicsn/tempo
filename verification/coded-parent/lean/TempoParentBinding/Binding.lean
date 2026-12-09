import CommonwareVerification.Check
import TempoParentBinding.Gen.Funs

/-! # Binding

Proves `decoded_parent_digest_matches`, `accepted_parent_is_selected`, `fresh_finality_binds_parent`, `quorums_include_honest_votes` of
`crates/consensus/src/consensus/coded/formal/claims.rs`.

Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result

namespace tempo_parent_binding.formal

noncomputable section

local instance : DecidableEq environment.model.Commitment := Classical.decEq _

namespace proofs

open claims

private theorem commitmentEq (a b : environment.model.Commitment) :
    environment.model.Commitment.Insts.CoreCmpPartialEqCommitment.eq a b = ok (decide (a = b)) := by
  cases a
  cases b
  simp [environment.model.Commitment.Insts.CoreCmpPartialEqCommitment.eq, environment.model.Commitment.mk.injEq]
  split_ifs <;> simp_all

theorem decoded_parent_digest_matches_true : claim% decoded_parent_digest_matches := by
  rintro ⟨execution, committed⟩
  simp [decoded_parent_digest_matches, parent_binding.execution_parent_matches, liftFun2]

theorem accepted_parent_is_selected_true : claim% accepted_parent_is_selected := by
  rintro ⟨⟨ev, ec⟩, ⟨sv, sc⟩, execution⟩
  simp [accepted_parent_is_selected, parent_binding.parent_matches,
    parent_binding.execution_parent_matches,
    environment.model.Commitment.Insts.CoreCmpPartialEqCommitment.eq, liftFun2]
  split_ifs <;> simp_all

private theorem app (candidate : environment.model.Reconstruction) (view : U64) (parent : environment.model.Commitment) :
    environment.harness.application_accepts candidate (view, parent) =
      ok (decide (candidate.fetched_parent = parent ∧
        candidate.context.parent.1 = view ∧ candidate.context.parent.2 = parent ∧
        candidate.execution_parent = candidate.context.parent.2.block)) := by
  obtain ⟨commitment, ⟨slot, embeddedView, embedded⟩, execution, fetched⟩ := candidate
  simp [environment.harness.application_accepts, parent_binding.parent_matches,
    parent_binding.execution_parent_matches, commitmentEq, liftFun2]
  split_ifs <;> simp_all

theorem fresh_finality_binds_parent_true : claim% fresh_finality_binds_parent := by
  rintro H Hash hash ⟨advertised, candidate, selected, fallback, quorum⟩ hHash
  obtain ⟨selectedTag, hSelected⟩ := hHash hash selected
  obtain ⟨embeddedTag, hEmbedded⟩ := hHash hash candidate.context
  obtain ⟨slot, view, parent⟩ := selected
  obtain ⟨commitment, ⟨embeddedSlot, embeddedView, embedded⟩, execution, fetched⟩ := candidate
  unfold fresh_finality_binds_parent
  by_cases hn : quorum.notarize ≤ quorum.fault_bound
  · simp only [hn, ite_true]
  by_cases hf : quorum.finalize ≤ quorum.fault_bound
  · simp only [hn, hf, ite_false, ite_true]
  simp only [hn, hf, ite_false, hSelected, hEmbedded]
  by_cases hc : commitment = advertised
  · subst advertised
    by_cases hs : selectedTag.val = commitment.context.val
    · by_cases he : embeddedTag.val = commitment.context.val
      · by_cases hv : embeddedView.val = view.val <;> by_cases hp : embedded = parent <;>
          cases fallback <;>
          simp [commitmentEq, app, claims.terms.binds_or_collides, bne_iff_ne, UScalar.eq_equiv,
            hs, he, hv, hp] <;>
          (intro hFetched hExecution; simp [hFetched, hExecution])
      · simp [commitmentEq, bne_iff_ne, UScalar.eq_equiv, he]
    · simp [bne_iff_ne, UScalar.eq_equiv, hs]
  · simp [commitmentEq, hc]

theorem quorums_include_honest_votes_true : claim% quorums_include_honest_votes := by
  rintro ⟨quorum, notarizeByzantine, finalizeByzantine⟩
  unfold quorums_include_honest_votes
  split_ifs <;> simp_all <;> omega

end proofs

end

end tempo_parent_binding.formal

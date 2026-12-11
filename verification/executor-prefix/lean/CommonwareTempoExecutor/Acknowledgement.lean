import CommonwareVerification.Check
import CommonwareTempoExecutor.Gen.Funs

/-! # Durable acknowledgements

Proves the local durability, redelivery and prefix agreement claims.
Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result

namespace tempo_verification_executor

open formal.environment.model

private theorem matched_endpoint (lowest limit persisted digest : U64)
    (pending : Option U64) (endpoint : U64)
    (matched : acknowledgement.release_endpoint core.cmp.PartialEqU64
      lowest limit persisted digest pending = ok (some endpoint)) :
    endpoint = persisted ∧ lowest ≤ persisted ∧ persisted ≤ limit ∧ pending = some digest := by
  cases pending <;>
    simp only [acknowledgement.release_endpoint] at matched <;>
    repeat' (split at matched <;> simp_all)

private theorem endpoint_total (o : Observation) :
    ∃ endpoint, o.endpoint = ok endpoint := by
  cases hp : o.pending_digest <;>
    simp only [Observation.endpoint, acknowledgement.lookup_limit,
      acknowledgement.release_endpoint, hp] <;>
    repeat' (split <;> simp_all)

private theorem releases_eval (o : Observation) (h endpoint : U64)
    (ran : o.endpoint = ok (some endpoint)) :
    o.releases h = ok (o.query_pending && decide (o.lowest_pending ≤ h) &&
      decide (h ≤ o.highest_pending) && decide (h ≤ endpoint)) := by
  have spec := U64.checked_add_bv_spec endpoint 1#u64
  cases next : U64.checked_add endpoint 1#u64 with
  | none =>
    rw [next] at spec
    have covered : h ≤ endpoint := by scalar_tac
    cases present : o.query_pending <;> by_cases lo : o.lowest_pending ≤ h <;>
      by_cases hi : h ≤ o.highest_pending <;>
      simp [Observation.releases, ran, present, lo, hi, covered, acknowledgement.drain_prefix,
        lift, next]
  | some splitAt =>
    rw [next] at spec
    have cut : h.val < splitAt.val ↔ h ≤ endpoint := by scalar_tac
    cases present : o.query_pending <;> by_cases lo : o.lowest_pending ≤ h <;>
      by_cases hi : h ≤ o.highest_pending <;> by_cases covered : h ≤ endpoint <;>
      simp [Observation.releases, ran, present, lo, hi, covered, acknowledgement.drain_prefix,
        Observation.releases.closure.Insts.CoreOpsFunctionFnOncePairOptionU64U64PairOptionU64OptionU64.call_once,
        lift, next, cut]

private theorem released_present (o : Observation) (h : U64) (released : o.releases h = ok true) :
    o.query_pending = true := by
  obtain ⟨out, ran⟩ := endpoint_total o
  cases out with
  | none => simp [Observation.releases, ran] at released
  | some endpoint =>
    rw [releases_eval o h endpoint ran] at released
    cases hp : o.query_pending
    · simp [hp] at released
    · rfl

theorem released_bounds (o : Observation) (h : U64)
    (released : o.releases h = ok true) :
    o.lowest_pending ≤ h ∧ h ≤ o.persisted_height ∧
    o.persisted_height ≤ o.highest_pending ∧
    o.persisted_height ≤ o.tracked_finalized ∧
    o.pending_digest = some o.persisted_digest := by
  obtain ⟨out, ran⟩ := endpoint_total o
  cases out with
  | none => simp [Observation.releases, ran] at released
  | some endpoint =>
    rw [releases_eval o h endpoint ran] at released
    have tests := Result.ok_injective released
    have lowest : o.lowest_pending ≤ h := by
      by_contra hl
      simp [hl] at tests
    have covered : h ≤ endpoint := by
      by_contra hc
      simp [hc] at tests
    by_cases notReady : o.lowest_pending > o.tracked_finalized
    · simp [Observation.endpoint, acknowledgement.lookup_limit, notReady] at ran
    · by_cases cappedByPending : o.highest_pending < o.tracked_finalized
      · have matchRun := matched_endpoint o.lowest_pending o.highest_pending o.persisted_height
          o.persisted_digest o.pending_digest endpoint
          (by simpa [Observation.endpoint, acknowledgement.lookup_limit,
            notReady, cappedByPending] using ran)
        obtain ⟨rfl, _, limit, digest⟩ := matchRun
        exact ⟨lowest, covered, limit, le_of_lt (lt_of_le_of_lt limit cappedByPending), digest⟩
      · have matchRun := matched_endpoint o.lowest_pending o.tracked_finalized o.persisted_height
          o.persisted_digest o.pending_digest endpoint
          (by simpa [Observation.endpoint, acknowledgement.lookup_limit,
            notReady, cappedByPending] using ran)
        obtain ⟨rfl, _, limit, digest⟩ := matchRun
        exact ⟨lowest, covered, le_trans limit (le_of_not_gt cappedByPending), limit, digest⟩

private theorem releases_total (o : Observation) (h : U64) :
    ∃ granted, o.releases h = ok granted := by
  obtain ⟨out, ran⟩ := endpoint_total o
  cases out with
  | none => exact ⟨false, by simp [Observation.releases, ran]⟩
  | some endpoint => exact ⟨_, releases_eval o h endpoint ran⟩

private theorem output {r : Result α} {P : α → Prop} (h : WP.spec r P) :
    ∃ x, r = ok x ∧ P x := by
  cases r <;> simp_all

private theorem increment_index (index : Usize) (bound : index.val < Usize.max) :
    ∃ next, index + 1#usize = ok next ∧ next.val = index.val + 1 :=
  output (Usize.add_spec (x := index) (y := 1#usize) (by scalar_tac))

private theorem select_release_loop_spec (disk payload height : U64)
    (reads : Slice Observation) (index : Usize) (fuel : Nat)
    (budget : reads.length - index.val ≤ fuel) :
    ∃ selected, Responses.select_release_loop disk payload height reads index = ok selected ∧
      ∀ chosen, selected = some chosen →
        chosen.release.releases height = ok true ∧
        chosen.disk_hash = disk ∧ chosen.finalized_payload = payload := by
  induction fuel generalizing index with
  | zero =>
    rw [Responses.select_release_loop]
    have outside : ¬ index.val < reads.length := by omega
    exact ⟨none, by simp [outside], by simp⟩
  | succ fuel ih =>
    rw [Responses.select_release_loop]
    split
    next guard =>
      have inRange : index.val < reads.length := guard
      obtain ⟨read, found, _⟩ := output (Slice.index_usize_spec reads index inRange)
      obtain ⟨released, ran⟩ := releases_total read height
      cases released
      · have bound : reads.length ≤ Usize.max := Slice.length_ineq reads
        obtain ⟨next, inc, hnext⟩ := increment_index index (by omega)
        obtain ⟨selected, rest, spec⟩ := ih next (by omega)
        exact ⟨selected, by simp [found, ran, inc, rest], spec⟩
      · exact ⟨some ⟨read, disk, payload⟩, by simp [found, ran], by simp_all⟩
    next =>
      exact ⟨none, rfl, by simp⟩

theorem selected_release (history : Responses) (height : U64) :
    ∃ selected, history.select_release height = ok selected ∧
      ∀ chosen, selected = some chosen →
        chosen.release.releases height = ok true ∧
        chosen.disk_hash = history.disk_hash ∧
        chosen.finalized_payload = history.finalized_payload := by
  exact select_release_loop_spec history.disk_hash history.finalized_payload height _ _ _ (Nat.le_refl _)

namespace formal.claims.proofs

theorem acknowledgement_is_covered_true : claim% acknowledgement_is_covered := by
  intro input
  obtain ⟨o, h⟩ := input
  unfold acknowledgement_is_covered
  have total := releases_total o h
  obtain ⟨granted, hr⟩ := total
  cases granted
  · simp [hr]
  · obtain ⟨hl, hp, hh, hf, hd⟩ := released_bounds o h hr
    simp [hr, released_present o h hr, hl, hp, hh, hf, hd]

theorem redelivery_requires_canonical_hash_true : claim% redelivery_requires_canonical_hash := by
  intro input
  obtain ⟨delivered, finalized, digest, canonical⟩ := input
  by_cases old : delivered ≤ finalized
  · cases canonical with
    | none => simp [redelivery_requires_canonical_hash, acknowledgement.admits_redelivery,
        acknowledgement.requires_canonical_match, old]
    | some canonical =>
      by_cases same : canonical = digest <;>
        simp [redelivery_requires_canonical_hash, acknowledgement.admits_redelivery,
          acknowledgement.requires_canonical_match, old, not_lt_of_ge old, same]
  · have next : finalized < delivered := lt_of_not_ge old
    simp [redelivery_requires_canonical_hash, acknowledgement.admits_redelivery,
      acknowledgement.requires_canonical_match, old, next]

theorem acknowledged_prefix_agreement_true : claim% acknowledged_prefix_agreement := by
  intro T C c input proj anc
  obtain ⟨a, b, h⟩ := input
  obtain ⟨ra, ea⟩ := releases_total a.release h
  obtain ⟨rb, eb⟩ := releases_total b.release h
  cases ra <;> cases rb <;> simp [acknowledged_prefix_agreement, ea, eb]
  have ha := (released_bounds a.release h ea).2.2.2.2
  have hb := (released_bounds b.release h eb).2.2.2.2
  obtain ⟨ad, had⟩ := anc c a.release.persisted_digest h
  obtain ⟨bd, hbd⟩ := anc c b.release.persisted_digest h
  obtain ⟨pa, hpa⟩ := proj c a.finalized_payload
  obtain ⟨pb, hpb⟩ := proj c b.finalized_payload
  obtain ⟨af, haf⟩ := anc c pa h
  obtain ⟨bf, hbf⟩ := anc c pb h
  by_cases same : a.finalized_payload = b.finalized_payload
  · have hp : pa = pb := by grind
    have hf : af = bf := by grind
    by_cases aa : a.disk_hash = ad <;> by_cases bb : b.disk_hash = bd <;>
      by_cases ar : ad = af <;> by_cases br : bd = bf <;>
      simp_all [History.consistent]
  · have diff : a.finalized_payload.val ≠ b.finalized_payload.val :=
      fun eq => same (UScalar.eq_of_val_eq eq)
    by_cases aa : a.disk_hash = ad <;> by_cases bb : b.disk_hash = bd <;>
      by_cases ar : ad = af <;> by_cases br : bd = bf <;>
      simp_all [History.consistent]

end formal.claims.proofs
end tempo_verification_executor

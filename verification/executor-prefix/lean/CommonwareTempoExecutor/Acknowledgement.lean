import CommonwareVerification.Check
import CommonwareTempoExecutor.Gen.Funs

/-! # Durable acknowledgements

Proves the local durability, redelivery and prefix agreement claims.
Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result

namespace tempo_verification_executor

theorem released_bounds (o : formal.environment.model.Observation) (h : U64)
    (released : o.releases h = ok true) :
    o.lowest_pending ≤ h ∧ h ≤ o.persisted_height ∧
    o.persisted_height ≤ o.highest_pending ∧
    o.persisted_height ≤ o.tracked_finalized ∧
    o.persisted_digest = o.pending_digest := by
  simp only [formal.environment.model.Observation.releases, acknowledgement.lookup_limit, acknowledgement.covers_prefix] at released
  split at released <;> simp_all
  split at released <;> simp_all
  all_goals
    split at released <;> simp_all
    split at released <;> simp_all
    split at released <;> simp_all
    all_goals scalar_tac

theorem admitted_redelivery_matches (delivered finalized : U64) (canonicalMatch : Bool)
    (admitted : formal.environment.model.admission delivered finalized canonicalMatch = ok true)
    (old : delivered ≤ finalized) : canonicalMatch = true := by
  simpa [formal.environment.model.admission, acknowledgement.requires_canonical_match, old] using admitted

private theorem releases_total (o : formal.environment.model.Observation) (h : U64) :
  ∃ granted, o.releases h = ok granted := by
  simp only [formal.environment.model.Observation.releases, acknowledgement.lookup_limit,
    acknowledgement.covers_prefix]
  repeat' split <;> simp_all
  all_goals
    by_cases hd : o.persisted_digest.val = o.pending_digest.val
    · exact Or.inr (UScalar.eq_of_val_eq hd)
    · exact Or.inl hd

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
    simp [hr, hl, hp, hh, hf, hd]

theorem redelivery_requires_canonical_hash_true : claim% redelivery_requires_canonical_hash := by
  intro input
  obtain ⟨delivered, finalized, canonicalMatch⟩ := input
  by_cases old : delivered ≤ finalized
  · cases canonicalMatch <;> simp [redelivery_requires_canonical_hash, formal.environment.model.admission,
      acknowledgement.requires_canonical_match, old]
  · have next : finalized < delivered := lt_of_not_ge old
    simp [redelivery_requires_canonical_hash, formal.environment.model.admission,
      acknowledgement.requires_canonical_match, old, next]

theorem acknowledged_prefix_agreement_true : claim% acknowledged_prefix_agreement := by
  intro T C c input proj anc
  obtain ⟨a, b, h⟩ := input
  obtain ⟨ra, ea⟩ := releases_total a.release h
  obtain ⟨rb, eb⟩ := releases_total b.release h
  obtain ⟨pa, hpa⟩ := proj c a.finalized_payload
  obtain ⟨pb, hpb⟩ := proj c b.finalized_payload
  obtain ⟨ad, had⟩ := anc c a.release.persisted_digest h
  obtain ⟨bd, hbd⟩ := anc c b.release.persisted_digest h
  obtain ⟨ap, hap⟩ := anc c a.release.pending_digest h
  obtain ⟨bp, hbp⟩ := anc c b.release.pending_digest h
  obtain ⟨af, haf⟩ := anc c pa h
  obtain ⟨bf, hbf⟩ := anc c pb h
  cases ra <;> cases rb <;>
    simp [acknowledged_prefix_agreement, formal.environment.model.History.consistent, ea, eb, hpa,
      hpb, had, hbd, hap, hbp, haf, hbf] <;>
    have ha := (released_bounds a.release h ea).2.2.2.2 <;>
    have hb := (released_bounds b.release h eb).2.2.2.2
  by_cases same : a.finalized_payload = b.finalized_payload
  · have hp : pa = pb := by grind
    have hab : af = bf := by grind
    have hadp : ad = ap := by grind
    have hbdp : bd = bp := by grind
    by_cases aa : a.disk_hash = ad <;> by_cases bb : b.disk_hash = bd <;>
      by_cases ar : ap = af <;> by_cases br : bp = bf <;> simp_all
  · have diff : a.finalized_payload.val ≠ b.finalized_payload.val :=
      fun eq => same (UScalar.eq_of_val_eq eq)
    by_cases aa : a.disk_hash = ad <;> by_cases bb : b.disk_hash = bd <;>
      by_cases ar : ap = af <;> by_cases br : bp = bf <;> simp_all

end formal.claims.proofs
end tempo_verification_executor

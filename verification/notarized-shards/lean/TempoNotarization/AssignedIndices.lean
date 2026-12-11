import CommonwareVerification.Check
import TempoNotarization.Gen.Funs

/-! # AssignedIndices

Proves `fresh_notarization_has_assigned_shard_evidence`, `assigned_shard_matches_vote`, `authenticated_roster_has_shards` of
`crates/consensus/src/consensus/coded/notarization/formal/claims.rs`.

Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std Result

private theorem result_of {r : Result α} {P : α → Prop} (h : r ⦃ v => P v ⦄) :
    ∃ x, r = .ok x ∧ P x := by cases r <;> simp_all

namespace tempo_verification_notarization.formal.proofs

open claims

attribute [local simp] environment.commonware.decisions.max_faults
  environment.commonware.decisions.quorum environment.commonware.decisions.minimum_shards

theorem fresh_notarization_has_assigned_shard_evidence_true :
    claim% fresh_notarization_has_assigned_shard_evidence := by
  rintro ⟨counts, signers⟩
  rcases counts with ⟨n, byzantine, checks, leader⟩
  by_cases hlo : 4 ≤ n.val
  · by_cases hhi : n.val ≤ 49153
    · by_cases hv : signers.val ≤ n.val
      · have cap : ¬ n.val < signers.val := by omega
        obtain ⟨n1, hn1, ⟨hn1v, _⟩⟩ :=
          result_of (Usize.sub_spec (x := n) (y := 1#usize) (by scalar_tac))
        obtain ⟨f, hf, hfv⟩ := UScalar.div_spec n1 (y := 3#usize) (by decide)
        obtain ⟨q, hq, ⟨hqv, _⟩⟩ := result_of (Usize.sub_spec (x := n) (y := f) (by scalar_tac))
        by_cases hqv' : signers.val < q.val
        · simp [fresh_notarization_has_assigned_shard_evidence, environment.model.admissible,
            notarization.supports_committee, hlo, hhi, cap, hn1, hf, hq, hqv']
        by_cases hb : f.val < byzantine.val
        · simp [fresh_notarization_has_assigned_shard_evidence, environment.model.admissible,
            notarization.supports_committee, hlo, hhi, cap, hn1, hf, hq, hb]
        obtain ⟨h, hh, ⟨hhv, _⟩⟩ :=
          result_of (Usize.sub_spec (x := signers) (y := byzantine) (by scalar_tac))
        obtain ⟨k, hk, hkv⟩ := result_of (Usize.add_spec (x := f) (y := 1#usize) (by scalar_tac))
        obtain ⟨k1, hk1, ⟨hk1v, _⟩⟩ :=
          result_of (Usize.sub_spec (x := k) (y := 1#usize) (by scalar_tac))
        let localCount : Usize := if leader then 1#usize else 0#usize
        have localBound : localCount.val ≤ 1 := by cases leader <;> simp [localCount]
        obtain ⟨limit, elimit, limitv, _⟩ := result_of
          (Usize.sub_spec (x := n) (y := localCount) (by scalar_tac))
        have loc : (if leader then ok 1#usize else ok 0#usize) = ok localCount := by
          cases leader <;> rfl
        by_cases enoughSpace : checks.val ≤ limit.val
        · obtain ⟨total, etotal, totalv⟩ := result_of
            (Usize.add_spec (x := checks) (y := localCount) (by scalar_tac))
          by_cases honest : h.val ≤ total.val
          · have thresholdMet : k.val ≤ total.val := by scalar_tac
            have peers : k1.val ≤ checks.val := by scalar_tac
            simp [fresh_notarization_has_assigned_shard_evidence, environment.model.admissible,
              notarization.supports_committee, hlo, hhi, cap, hn1, hf, hq, hqv', hb,
              loc, hh, elimit, enoughSpace, etotal, honest, hk, thresholdMet, hk1, peers]
          · simp [fresh_notarization_has_assigned_shard_evidence, environment.model.admissible,
              notarization.supports_committee, hlo, hhi, cap, hn1, hf, hq,
              loc, hh, elimit, etotal, honest]
        · simp [fresh_notarization_has_assigned_shard_evidence, environment.model.admissible,
            notarization.supports_committee, hlo, hhi, cap, hn1, hf, hq,
            loc, hh, elimit, enoughSpace]
      · have tooMany : n.val < signers.val := by omega
        simp [fresh_notarization_has_assigned_shard_evidence, environment.model.admissible,
          notarization.supports_committee, hlo, hhi, tooMany]
    · simp [fresh_notarization_has_assigned_shard_evidence, environment.model.admissible,
        notarization.supports_committee, hlo, hhi]
  · simp [fresh_notarization_has_assigned_shard_evidence, environment.model.admissible,
      notarization.supports_committee, hlo]

open environment.commonware.decisions

open environment.model in
private theorem evidence_spec (m : Member) (i p : Usize) (c : U64) :
    evidence m i p c = ok (
      if m.voted_for = some c then
        if m.byzantine then .Byzantine
        else if (match m.received with
          | none => false
          | some shard => decide (shard.commitment = c ∧ i = shard.index ∧ shard.passed = true))
        then .Checked
        else if i = p ∧ m.encoded = some c then .Encoded
        else .Invalid
      else .Absent) := by
  obtain ⟨vote, faulty, received, encoded⟩ := m
  cases vote with
  | none => simp [evidence]
  | some v =>
    by_cases hVote : v = c
    · subst v
      cases faulty
      · rcases received with _ | ⟨root, slot, passed⟩
        · cases encoded <;> by_cases hp : i = p <;>
            simp_all [evidence, is_assigned_shard_ready, mark_dispersed, mark_proposed,
              fresh_verification, forward_shard_verification, UScalar.eq_equiv]
          split_ifs <;> simp_all
        · cases encoded <;> cases passed <;>
            by_cases hRoot : root = c <;> by_cases hi : i = slot <;> by_cases hp : i = p <;>
            simp_all [evidence, is_assigned_shard, verify_assigned_shard, is_assigned_shard_ready,
              mark_dispersed, mark_proposed, fresh_verification, forward_shard_verification,
              UScalar.eq_equiv] <;>
            (split_ifs <;> simp_all)
      · simp [evidence]
    · simp_all [evidence, UScalar.eq_equiv]

theorem assigned_shard_matches_vote_true : claim% assigned_shard_matches_vote := by
  rintro ⟨m, index, proposer, commitment⟩
  obtain ⟨vote, faulty, received, encoded⟩ := m
  cases vote <;> cases faulty <;> rcases received with _ | ⟨root, slot, passed⟩ <;>
    cases encoded <;> simp [assigned_shard_matches_vote, evidence_spec] <;>
    (repeat' (split_ifs <;> simp_all [eq_comm]))

private theorem evidence_total (m : environment.model.Member) (i p : Usize) (c : U64) :
    ∃ e, environment.model.evidence m i p c = ok e := by
  rw [evidence_spec]
  exact ⟨_, rfl⟩

private theorem collect_total (ms : Slice environment.model.Member) (p : Usize) (c : U64)
    (n bad verified : Usize) (encoded : Bool) (i : Usize) :
    ∃ o, environment.model.collect_loop ms p c n bad verified encoded i = ok o := by
  rw [environment.model.collect_loop]
  split
  next guard =>
    obtain ⟨m, hm, _⟩ := result_of (Slice.index_usize_spec ms i guard)
    obtain ⟨e, he⟩ := evidence_total m i p c
    obtain ⟨j, ej, vj⟩ := result_of (Usize.add_spec (x := i) (y := 1#usize) (by scalar_tac))
    change j.val = i.val + 1 at vj
    have lt : i.val < ms.length := guard
    cases e <;> simp [hm, he, ej, lift]
    all_goals apply collect_total
  next => simp
termination_by ms.length - i.val
decreasing_by all_goals simp only [Slice.length] at *; scalar_tac

theorem counted_quorum_has_shards_true : claim% counted_quorum_has_shards := by
  rintro ⟨c⟩
  obtain ⟨n, b, checks, encoded⟩ := c
  by_cases low : 4 ≤ n.val <;> by_cases high : n.val ≤ 49153 <;>
    simp [counted_quorum_has_shards, notarization.supports_committee, low, high]
  obtain ⟨n1, en, nv, _⟩ := result_of (Usize.sub_spec (x := n) (y := 1#usize) (by scalar_tac))
  obtain ⟨f, ef, fv⟩ := UScalar.div_spec n1 (y := 3#usize) (by decide)
  by_cases over : f.val < b.val
  · simp [en, ef, over]
  obtain ⟨q, eq, qv, _⟩ := result_of (Usize.sub_spec (x := n) (y := f) (by scalar_tac))
  obtain ⟨hon, eh, hv, _⟩ := result_of (Usize.sub_spec (x := q) (y := b) (by scalar_tac))
  obtain ⟨k, ek, kv⟩ := result_of (Usize.add_spec (x := f) (y := 1#usize) (by scalar_tac))
  let localCount : Usize := if encoded then 1#usize else 0#usize
  have small : localCount.val ≤ 1 := by cases encoded <;> simp [localCount]
  have loc : (if encoded then ok 1#usize else ok 0#usize) = ok localCount := by cases encoded <;> rfl
  obtain ⟨peers, ep, pv, _⟩ := result_of (Usize.sub_spec (x := hon) (y := localCount) (by scalar_tac))
  obtain ⟨needed, et, tv, _⟩ := result_of (Usize.sub_spec (x := k) (y := localCount) (by scalar_tac))
  by_cases few : checks.val < peers.val
  · simp [en, ef, loc, eq, eh, ep, few]
  have neededMet : needed.val ≤ checks.val := by scalar_tac
  have fMet : f.val ≤ checks.val := by scalar_tac
  simp [en, ef, over, loc, eq, eh, ep, ek, et, neededMet, fMet]

theorem authenticated_roster_has_shards_true : claim% authenticated_roster_has_shards := by
  rintro ⟨members, p, c⟩
  unfold authenticated_roster_has_shards
  dsimp only
  generalize alloc.vec.Vec.deref members = ms
  obtain ⟨o, ho⟩ := collect_total ms p c (Slice.len ms) 0#usize 0#usize false 0#usize
  cases o <;> simp [environment.model.collect,
    notarization.supports_committee, ho, counted_quorum_has_shards_true] <;>
    (repeat' (split_ifs <;> simp_all))

end tempo_verification_notarization.formal.proofs


namespace tempo_verification_notarization.formal
open environment.model

/-- A successful roster scan counts each witnessed slot at most once. The
index compared with the received shard is also the committee array index. -/
private theorem checked_bound (ms : Slice Member) (p : Usize) (c : U64)
    (n bad seen : Usize) (encoded : Bool) (i : Usize) (out : Counts)
    (slots : Finset Nat)
    (attributed : ∀ j m, ms.index_usize j = ok m → evidence m j p c = ok .Checked → j.val ∈ slots)
    (run : collect_loop ms p c n bad seen encoded i = ok (some out)) :
    out.peer_shard_checks.val ≤ seen.val + (slots.filter (fun k => i.val ≤ k)).card := by
  rw [collect_loop] at run
  split at run
  next guard =>
    have lt : i.val < ms.length := guard
    obtain ⟨m, hm, _⟩ := result_of (Slice.index_usize_spec ms i guard)
    obtain ⟨j, ej, inc⟩ := result_of (Usize.add_spec (x := i) (y := 1#usize) (by scalar_tac))
    change j.val = i.val + 1 at inc
    obtain ⟨e, he⟩ := proofs.evidence_total m i p c
    let old := slots.filter (fun k => i.val ≤ k)
    let rest := slots.filter (fun k => j.val ≤ k)
    have incl : rest ⊆ old := by
      intro k hk
      simp only [rest, Finset.mem_filter] at hk
      exact Finset.mem_filter.mpr ⟨hk.1, by omega⟩
    have mono := Finset.card_le_card incl
    cases e <;> simp [hm, he, ej, lift] at run
    case Checked =>
      have present : i.val ∈ old := Finset.mem_filter.mpr ⟨attributed i m hm he, Nat.le_refl _⟩
      have removed : i.val ∉ rest := by simp [rest, inc]
      have shrink : rest.card < old.card :=
        Finset.card_lt_card (Finset.ssubset_iff_subset_ne.mpr ⟨incl, fun eq => removed (eq ▸ present)⟩)
      have step := checked_bound ms p c n bad _ encoded j out slots attributed run
      have sat : (core.num.Usize.saturating_add seen 1#usize).val ≤ seen.val + 1 := by
        change (min _ (seen.val + 1)) % _ ≤ seen.val + 1
        exact (Nat.mod_le _ _).trans (min_le_right _ _)
      change out.peer_shard_checks.val ≤ seen.val + old.card
      change _ ≤ _ + rest.card at step
      omega
    all_goals
      have step := checked_bound ms p c n _ seen _ j out slots attributed run
      change out.peer_shard_checks.val ≤ seen.val + rest.card at step
      exact step.trans (Nat.add_le_add_left mono _)
  next =>
    simp at run
    cases run
    simp
termination_by ms.length - i.val
decreasing_by all_goals simp only [Slice.length] at *; scalar_tac

private theorem encoded_origin (ms : Slice Member) (p : Usize) (c : U64)
    (n bad seen : Usize) (encoded : Bool) (i : Usize) (out : Counts)
    (run : collect_loop ms p c n bad seen encoded i = ok (some out))
    (retained : out.proposer_encoded = true) :
    encoded = true ∨ ∃ m, ms.index_usize p = ok m ∧ evidence m p p c = ok .Encoded := by
  rw [collect_loop] at run
  split at run
  next guard =>
    have lt : i.val < ms.length := guard
    obtain ⟨m, hm, _⟩ := result_of (Slice.index_usize_spec ms i guard)
    obtain ⟨j, ej, inc⟩ := result_of (Usize.add_spec (x := i) (y := 1#usize) (by scalar_tac))
    change j.val = i.val + 1 at inc
    obtain ⟨e, he⟩ := proofs.evidence_total m i p c
    cases e <;> simp [hm, he, ej, lift] at run
    case Encoded =>
      by_cases eqn : i = p
      · subst i; exact Or.inr ⟨m, hm, he⟩
      · simp [proofs.evidence_spec, eqn] at he
        split_ifs at he
    all_goals exact encoded_origin ms p c n _ _ encoded j out run retained
  next =>
    simp at run
    cases run
    exact Or.inl retained
termination_by ms.length - i.val
decreasing_by all_goals simp only [Slice.length] at *; scalar_tac

/-- This finite set is computed from the original independent peer inputs.
A provider cannot increase the count by repeating a receipt for one slot. -/
theorem distinct_checked_slots (ms : Slice Member) (p : Usize) (c : U64) (out : Counts)
    (run : collect ms p c = ok (some out)) :
    ∃ slots : Finset Nat, out.peer_shard_checks.val ≤ slots.card ∧
      (∀ k ∈ slots, ∃ j m, k = j.val ∧ ms.index_usize j = ok m ∧
        evidence m j p c = ok .Checked) ∧
      (out.proposer_encoded = true → p.val ∉ slots ∧
        ∃ m, ms.index_usize p = ok m ∧ evidence m p p c = ok .Encoded) := by
  classical
  let slots := (Finset.range ms.length).filter fun k =>
    ∃ j : Usize, ∃ m, k = j.val ∧ ms.index_usize j = ok m ∧ evidence m j p c = ok .Checked
  have present : ∀ j m, ms.index_usize j = ok m → evidence m j p c = ok .Checked → j.val ∈ slots := by
    intro j m hj he
    have inside : j.val < ms.length := by
      by_contra outside
      simp [Slice.index_usize, outside] at hj
    exact Finset.mem_filter.mpr ⟨Finset.mem_range.mpr inside, j, m, rfl, hj, he⟩
  by_cases lo : 4 ≤ ms.val.length <;> by_cases hi : ms.val.length ≤ 49153 <;>
    simp [collect, notarization.supports_committee, lo, hi] at run
  obtain bound := checked_bound ms p c ms.len 0#usize 0#usize false 0#usize out slots present run
  refine ⟨slots, by simpa using bound, fun _ hk => (Finset.mem_filter.mp hk).2, ?_⟩
  intro flag
  obtain origin := encoded_origin ms p c ms.len 0#usize 0#usize false 0#usize out run flag
  obtain ⟨m, hm, he⟩ := origin.resolve_left (by decide)
  refine ⟨?_, m, hm, he⟩
  intro member
  obtain ⟨j, m', same, read, check⟩ := (Finset.mem_filter.mp member).2
  have eqn : p = j := UScalar.eq_of_val_eq same
  subst j
  have memberEq := Result.ok_injective (hm.symm.trans read)
  subst m'
  simp [he] at check

/-- The independently attributed fresh quorum supplies a decoding threshold
of distinct honest indices. Only the proposer can use local encoding. -/
theorem notarized_indices (ms : Slice Member) (p : Usize) (c : U64) (out : Counts)
    (run : collect ms p c = ok (some out)) (size : 4 ≤ ms.length)
    (faults : out.byzantine_signers.val ≤ (ms.length - 1) / 3)
    (quorum : ms.length - (ms.length - 1) / 3 ≤
      out.byzantine_signers.val + out.peer_shard_checks.val + out.proposer_encoded.toNat) :
    ∃ peers : Finset Nat,
      (∀ k ∈ peers, ∃ j m, k = j.val ∧ ms.index_usize j = ok m ∧ evidence m j p c = ok .Checked) ∧
      (ms.length - 1) / 3 ≤ peers.card ∧
      (out.proposer_encoded = true → p.val ∉ peers ∧ ∃ m,
        ms.index_usize p = ok m ∧ evidence m p p c = ok .Encoded) ∧
      (ms.length - 1) / 3 + 1 ≤ (if out.proposer_encoded then insert p.val peers else peers).card := by
  simp only [Slice.length] at size faults quorum ⊢
  obtain ⟨peers, bound, checked, encoded⟩ := distinct_checked_slots ms p c out run
  refine ⟨peers, checked, ?_, encoded, ?_⟩
  · cases flag : out.proposer_encoded <;> simp [flag] at quorum <;> omega
  · cases flag : out.proposer_encoded
    · simp [flag] at quorum ⊢
      omega
    · have missing := (encoded flag).1
      simp [flag, missing] at quorum ⊢
      omega

end tempo_verification_notarization.formal

/-- info: 'tempo_verification_notarization.formal.notarized_indices' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms tempo_verification_notarization.formal.notarized_indices

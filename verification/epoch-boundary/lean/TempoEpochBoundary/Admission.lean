import CommonwareVerification.Check
import TempoEpochBoundary.Gen.Funs

/-! # Admission

Proves `boundary_admission` of
`crates/consensus/src/epoch/manager/boundary/formal/claims.rs`.

Checked; nothing here is trusted.
-/

open Aeneas Aeneas.Std

namespace tempo_verification_epoch_boundary.formal

namespace proofs

theorem boundary_admission_true : claim% claims.boundary_admission := by
  rintro ⟨evidence, height, outgoing, incoming, floor⟩
  rcases floor with ⟨floor, timestamp⟩
  rcases evidence with ⟨hh, fh, epoch, cert, hd, fd, ⟨op, om⟩, ⟨tp, tm⟩⟩
  cases cert <;> cases outgoing <;>
    by_cases h1 : hh = height <;>
    by_cases h2 : fh = height <;>
    by_cases h3 : hd = fd <;>
    by_cases h4 : epoch = incoming <;>
    by_cases h5 : op = tp <;>
    by_cases h6 : om = tm <;>
    simp [claims.boundary_admission, boundary.Boundary.bind_floor, liftFun2,
      h1, h2, h3, h4, h5, h6]
  split <;> simp_all

end proofs

theorem bind_floor_preserves {D P M T : Type _}
    (deq : core.cmp.PartialEq D D) (peq : core.cmp.PartialEq P P) (meq : core.cmp.PartialEq M M)
    (b : boundary.Boundary D P M) (height incoming : U64)
    (outgoing : Option U64) (floor accepted : T)
    (h : b.bind_floor deq peq meq height outgoing incoming floor = .ok (.some accepted)) :
    accepted = floor := by
  unfold boundary.Boundary.bind_floor at h
  generalize (if b.header_height = height then _ else _) = result at h
  cases result using Result.cases <;> simp_all <;> split at h <;> simp_all

end tempo_verification_epoch_boundary.formal

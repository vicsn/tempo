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
  cases he : evidence.certificate_epoch <;> cases outgoing <;>
    by_cases h1 : evidence.header_height = height <;>
    by_cases h2 : evidence.finalized_height = height <;>
    by_cases h3 : evidence.header_identity = evidence.finalized_identity <;>
    by_cases h4 : evidence.outcome_epoch = incoming <;>
    by_cases h5 : evidence.outcome_committee = evidence.transition_committee <;>
    simp [claims.boundary_admission, environment.model.Evidence.observe, boundary.Boundary.bind_floor,
      he, h1, h2, h3, h4, h5]
  split <;> simp_all

end proofs

theorem bind_floor_preserves {T : Type _} (b : boundary.Boundary) (height incoming : U64)
    (outgoing : Option U64) (floor accepted : T)
    (h : b.bind_floor height outgoing incoming floor = .ok (.some accepted)) :
    accepted = floor := by
  rcases b with ⟨headerHeight, finalizedHeight, outcomeEpoch, certificateEpoch, digest, committee⟩
  cases certificateEpoch <;> cases outgoing <;> cases digest <;> cases committee <;>
    by_cases h1 : headerHeight = height <;>
    by_cases h2 : finalizedHeight = height <;>
    by_cases h3 : outcomeEpoch = incoming <;>
    simp_all [boundary.Boundary.bind_floor]
  split at h <;> simp_all

end tempo_verification_epoch_boundary.formal

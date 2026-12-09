import CommonwareVerification.Check
import TempoEpochBoundary.Gen.Funs

open Aeneas Aeneas.Std

namespace tempo_verification_epoch_boundary

theorem claims.boundary_admission.holds : claim% claims.boundary_admission := by
  intro evidence height outgoing incoming floor
  rcases floor with ⟨floor, timestamp⟩
  cases he : evidence.certificate_epoch <;> cases outgoing <;>
    by_cases h1 : evidence.header_height = height <;>
    by_cases h2 : evidence.finalized_height = height <;>
    by_cases h3 : evidence.header_identity = evidence.finalized_identity <;>
    by_cases h4 : evidence.outcome_epoch = incoming <;>
    by_cases h5 : evidence.outcome_committee = evidence.transition_committee <;>
    simp [claims.boundary_admission, model.Evidence.observe, boundary.Boundary.bind_floor,
      he, h1, h2, h3, h4, h5]
  split <;> simp_all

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

end tempo_verification_epoch_boundary

/--
info: checked the claims [boundary_admission]
of tempo_verification_epoch_boundary.claims
-/
#guard_msgs in
#check_claims tempo_verification_epoch_boundary.claims

import TempoFreshValidity.Holds
import TempoFreshValidity.Certificate

/-! # Verification target

Checks every theorem attached to the executable claim namespace.
Checked; nothing here is trusted.
-/

/--
info: checked the claims [callback_preserves_checked_subject,
 certified_application_witness,
 finalized_subject_is_valid,
 fresh_witness_has_passed_all_checks]
of tempo_verification_fresh_validity.formal.claims
-/
#guard_msgs (whitespace := lax) in
#check_claims tempo_verification_fresh_validity.formal.claims

/-- info: 'TempoFreshValidity.certified_application_witness' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms TempoFreshValidity.certified_application_witness

/-- info: 'TempoFreshValidity.attributed_application_witness' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms TempoFreshValidity.attributed_application_witness

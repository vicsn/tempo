import CommonwareTempoExecutor.Holds

/-! # Verification target

Checks every theorem attached to the executable claim namespace.
Checked; nothing here is trusted.
-/

/--
info: checked the claims [acknowledged_prefix_agreement,
 acknowledgement_is_covered,
 authenticated_acknowledgements_agree,
 redelivery_requires_canonical_hash]
of tempo_verification_executor.formal.claims
-/
#guard_msgs (whitespace := lax) in
#check_claims tempo_verification_executor.formal.claims

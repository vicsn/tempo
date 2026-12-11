//! Epoch aware schemes and peers.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use crate::finalization_verifier::rules::{registered, retain_scope};
use commonware_consensus::{simplex::scheme::bls12381_threshold::vrf::Scheme, types::Epoch};
use commonware_cryptography::{
    bls12381::primitives::variant::MinSig,
    certificate::{Provider, Scoped},
    ed25519::PublicKey,
};

struct Entry {
    scheme: Arc<Scheme<PublicKey, MinSig>>,
    fallback: bool,
}

#[derive(Clone)]
pub(crate) struct SchemeProvider {
    inner: Arc<Mutex<HashMap<Epoch, Entry>>>,
}

impl SchemeProvider {
    pub(crate) fn new() -> Self {
        Self {
            inner: Default::default(),
        }
    }

    /// Register an authenticated scheme, replacing any speculative fallback.
    ///
    /// Panics if an authenticated scheme for the epoch already has a different identity.
    pub(crate) fn register(&self, epoch: Epoch, scheme: Scheme<PublicKey, MinSig>) -> bool {
        let mut schemes = self.inner.lock().unwrap();
        if let Some(existing) = schemes.get(&epoch)
            && !existing.fallback
        {
            assert_eq!(
                existing.scheme.identity(),
                scheme.identity(),
                "network identity mismatch in epoch `{epoch}`: registered `{}`, got `{}`; \
                refusing to replace registered scheme",
                existing.scheme.identity(),
                scheme.identity(),
            );
        }
        schemes
            .insert(
                epoch,
                Entry {
                    scheme: Arc::new(scheme),
                    fallback: false,
                },
            )
            .is_none()
    }

    /// Read an authenticated scope for choosing a verifier.
    pub(crate) fn registered_scheme(&self, epoch: Epoch) -> Option<Arc<Scheme<PublicKey, MinSig>>> {
        let schemes = self.inner.lock().unwrap();
        let entry = schemes
            .get(&epoch)
            .map(|entry| (&entry.scheme, entry.fallback));
        registered(entry).cloned()
    }

    /// Make a successful speculative verification available to Marshal.
    pub(crate) fn cache_fallback(&self, epoch: Epoch, scheme: Arc<Scheme<PublicKey, MinSig>>) {
        self.inner.lock().unwrap().entry(epoch).or_insert(Entry {
            scheme,
            fallback: true,
        });
    }

    /// Evict speculative schemes in the range superseded by an authenticated rotation.
    pub(crate) fn retire_fallbacks(&self, rotation: Epoch) {
        self.inner
            .lock()
            .unwrap()
            .retain(|epoch, entry| retain_scope(entry.fallback, epoch.get(), rotation.get()));
    }

    pub(crate) fn delete(&self, epoch: &Epoch) -> bool {
        self.inner.lock().unwrap().remove(epoch).is_some()
    }
}

impl Provider for SchemeProvider {
    type Scope = Epoch;
    type Scheme = Scheme<PublicKey, MinSig>;

    fn scoped(&self, scope: Self::Scope) -> Option<Scoped<Self::Scheme>> {
        self.inner
            .lock()
            .unwrap()
            .get(&scope)
            .map(|entry| Scoped::scheme(entry.scheme.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::NAMESPACE, test_utils::dkg_fixture};
    use commonware_runtime::{Runner as _, deterministic};

    #[test]
    fn registered_identity_allows_scheme_upgrades() {
        deterministic::Runner::default().start(|mut context| async move {
            let epoch = Epoch::new(2);
            let fixture = dkg_fixture(&mut context, epoch);
            let provider = SchemeProvider::new();
            assert!(provider.register(
                epoch,
                Scheme::certificate_verifier(NAMESPACE, *fixture.outcome.network_identity()),
            ));
            assert!(!provider.register(
                epoch,
                Scheme::verifier(
                    NAMESPACE,
                    fixture.outcome.players().clone(),
                    fixture.outcome.sharing().clone(),
                ),
            ));
            assert_eq!(
                provider.scheme(epoch).unwrap().participants(),
                fixture.outcome.players(),
            );
            assert!(!provider.register(epoch, fixture.schemes[0].clone()));
            let installed = provider.scheme(epoch).unwrap();
            assert_eq!(installed.identity(), fixture.outcome.network_identity());
            assert!(installed.share().is_some());
        });
    }

    #[test]
    fn registered_identity_allows_earlier_and_later_epochs() {
        deterministic::Runner::default().start(|mut context| async move {
            let epoch = Epoch::new(2);
            let fixture = dkg_fixture(&mut context, epoch);
            let rotated = dkg_fixture(&mut context, epoch.next());
            let provider = SchemeProvider::new();
            provider.register(
                epoch,
                Scheme::certificate_verifier(NAMESPACE, *fixture.outcome.network_identity()),
            );
            assert!(provider.register(epoch.previous().unwrap(), rotated.schemes[0].clone()));
            assert!(provider.register(epoch.next(), rotated.schemes[0].clone()));
            assert_eq!(
                provider.scheme(epoch).unwrap().identity(),
                fixture.outcome.network_identity()
            );
        });
    }

    #[test]
    fn rotation_retires_only_fallbacks_at_or_after_its_epoch() {
        deterministic::Runner::default().start(|mut context| async move {
            let provider = SchemeProvider::new();
            let rotation = Epoch::new(2);
            let previous = Epoch::new(1);
            let future = Epoch::new(3);
            let retained = Epoch::new(4);
            let fixture = dkg_fixture(&mut context, rotation);
            let scheme = fixture.schemes[0].clone();
            for epoch in [previous, rotation, future, retained] {
                provider.cache_fallback(epoch, Arc::new(scheme.clone()));
                assert!(provider.registered_scheme(epoch).is_none());
            }
            assert!(!provider.register(retained, scheme));
            let historical = provider.scheme(previous).unwrap();
            let registered = provider.registered_scheme(retained).unwrap();
            provider.retire_fallbacks(rotation);
            assert!(Arc::ptr_eq(
                &historical,
                &provider.scheme(previous).unwrap()
            ));
            assert!(provider.registered_scheme(previous).is_none());
            assert!(provider.scheme(rotation).is_none());
            assert!(provider.scheme(future).is_none());
            assert!(Arc::ptr_eq(
                &registered,
                &provider.registered_scheme(retained).unwrap()
            ));
        });
    }

    fn register_conflicting_identity(kind: usize) {
        deterministic::Runner::default().start(|mut context| async move {
            let epoch = Epoch::new(2);
            let fixture = dkg_fixture(&mut context, epoch);
            let rotated = dkg_fixture(&mut context, epoch.next());
            let provider = SchemeProvider::new();
            provider.register(
                epoch,
                Scheme::certificate_verifier(NAMESPACE, *fixture.outcome.network_identity()),
            );
            let candidate = match kind {
                0 => Scheme::certificate_verifier(NAMESPACE, *rotated.outcome.network_identity()),
                1 => Scheme::verifier(
                    NAMESPACE,
                    rotated.outcome.players().clone(),
                    rotated.outcome.sharing().clone(),
                ),
                _ => rotated.schemes[0].clone(),
            };
            provider.register(epoch, candidate);
        });
    }

    #[test]
    #[should_panic(expected = "network identity mismatch")]
    fn conflicting_certificate_verifier_panics() {
        register_conflicting_identity(0);
    }

    #[test]
    #[should_panic(expected = "network identity mismatch")]
    fn conflicting_verifier_panics() {
        register_conflicting_identity(1);
    }

    #[test]
    #[should_panic(expected = "network identity mismatch")]
    fn conflicting_signer_panics() {
        register_conflicting_identity(2);
    }
}

/*
 * chrono-protocol
 * signer_hint.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Snapshot-local SECRET hint; never serde, global state, or authorization.
use super::*;
use openmls_basic_credential::PreparedOperationSignerKey;
use openmls_memory_storage::SharedValue;
use std::sync::Mutex;

pub(super) type SignerHint = Arc<Mutex<Option<CachedSigner>>>;
const PROFILE: &str = "STMLS-SIGNER-HINT-v1/mls10-suite0001";

pub(super) struct CachedSigner {
    map: SharedMap,
    row: SignerRow,
    identity: Vec<u8>,
    public: Vec<u8>,
    scheme: SignatureScheme,
    profile: &'static str,
    prepared: PreparedOperationSignerKey,
}

/// Only exact Snapshot/provider/row/source validation can construct this lease.
/// Opaque move-only ownership preserves the original private row proof on a hit.
pub(super) struct SignerLease {
    row: SignerRow,
    prepared: PreparedOperationSignerKey,
}
impl SignerLease {
    pub(super) fn into_parts(self) -> (SignerRow, PreparedOperationSignerKey) {
        (self.row, self.prepared)
    }
}

/// Private typed proof of the authoritative immutable signing row. The key
/// layout is the pinned MemoryStorage profile; no secret JSON copy is created.
pub(super) struct SignerRow {
    key: Vec<u8>,
    value: SharedValue,
    identity: Vec<u8>,
    public: Vec<u8>,
    scheme: SignatureScheme,
    profile: &'static str,
}
impl SignerRow {
    pub(super) fn read(state: &Snapshot, source: &SignatureKeyPair) -> Option<Self> {
        if source.public() != state.signature_public.as_slice()
            || source.signature_scheme() != SUITE.signature_algorithm()
        {
            return None;
        }
        #[cfg(test)]
        ROW_LOOKUPS.with(|n| n.set(n.get() + 1));
        let mut key = b"SignatureKeyPair".to_vec();
        key.extend_from_slice(&serde_json::to_vec(&source.id()).ok()?);
        key.extend_from_slice(&openmls_traits::storage::CURRENT_VERSION.to_be_bytes());
        let value = state.kv.get(&key)?.clone();
        Some(Self {
            key,
            value,
            identity: state.identity.clone(),
            public: state.signature_public.clone(),
            scheme: source.signature_scheme(),
            profile: PROFILE,
        })
    }
    fn unchanged_in(&self, state: &Snapshot) -> bool {
        self.identity == state.identity
            && self.public == state.signature_public
            && self.scheme == SUITE.signature_algorithm()
            && self.profile == PROFILE
            && state
                .kv
                .get(&self.key)
                .is_some_and(|row| row.ptr_eq(&self.value))
    }
}

pub(super) fn empty() -> SignerHint {
    Arc::new(Mutex::new(None))
}

pub(super) fn may_sign(operation: &Operation) -> bool {
    matches!(
        operation,
        Operation::KeyPackage
            | Operation::Open { .. }
            | Operation::Send(_)
            | Operation::SendBound { .. }
            | Operation::SendBoundAttachments { .. }
            | Operation::SendBoundControl { .. }
            | Operation::Update
    )
}

impl Snapshot {
    pub(super) fn take_signer_hint(
        &self,
        provider: &ProfileProvider,
        source: &SignatureKeyPair,
    ) -> Result<Option<SignerLease>> {
        let Some(cached) = self
            .signer_hint
            .lock()
            .ok()
            .and_then(|mut slot| slot.take())
        else {
            // No possible hit: the operation's authoritative validation still
            // runs, but the cache adds neither a provider lock nor row lookup.
            return Ok(None);
        };
        #[cfg(test)]
        PROVIDER_READS.with(|n| n.set(n.get() + 1));
        let provider_matches = {
            let map = provider
                .storage()
                .values
                .read()
                .map_err(|_| Error::StateUnavailable)?;
            self.kv.ptr_eq(&map)
        };
        if provider_matches
            && cached.map.ptr_eq(&self.kv)
            && cached.row.unchanged_in(self)
            && cached.identity == self.identity
            && cached.public == self.signature_public
            && cached.scheme == SUITE.signature_algorithm()
            && cached.profile == PROFILE
            && cached.prepared.matches_source(source)
        {
            #[cfg(test)]
            HITS.with(|n| n.set(n.get() + 1));
            return Ok(Some(SignerLease {
                row: cached.row,
                prepared: cached.prepared,
            }));
        }
        Ok(None)
    }

    pub(super) fn bind_signer_hint(
        &mut self,
        row: SignerRow,
        source: &SignatureKeyPair,
        prepared: PreparedOperationSignerKey,
    ) {
        // A ratchet update changes the full map. Only the SAME immutable signing
        // row and full typed source proof can authorize moving the key onward.
        if !row.unchanged_in(self)
            || source.public() != self.signature_public.as_slice()
            || source.signature_scheme() != SUITE.signature_algorithm()
            || !prepared.matches_source(source)
        {
            return;
        }
        self.signer_hint = Arc::new(Mutex::new(Some(CachedSigner {
            map: self.kv.clone(),
            row,
            identity: self.identity.clone(),
            public: self.signature_public.clone(),
            scheme: SUITE.signature_algorithm(),
            profile: PROFILE,
            prepared,
        })));
    }
}

#[cfg(test)]
thread_local! {
    pub(super) static HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static SIGNING_HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static COLD_SIGNERS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static CARRIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static ROW_LOOKUPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static PROVIDER_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(test)]
mod row_tests {
    use super::*;
    #[test]
    fn row_proof_is_exact_pinned_storage_read_source_not_public_metadata() {
        let state = Snapshot::bootstrap(b"public dummy credential").unwrap();
        let provider = state.provider().unwrap();
        let source = read_operation_signer(&state, &provider).unwrap();
        let row = SignerRow::read(&state, &source).unwrap();
        let stored: SignatureKeyPair =
            openmls_memory_storage::decode_entity_value(row.value.as_ref()).unwrap();
        let expected = zeroize::Zeroizing::new(serde_json::to_vec(&source).unwrap());
        let actual = zeroize::Zeroizing::new(serde_json::to_vec(&stored).unwrap());
        assert!(actual.as_slice() == expected.as_slice());
        assert!(row.unchanged_in(&state));
    }
}

#[cfg(test)]
mod rebind_tests {
    use super::*;
    use crate::selected_group_tests::{pair, route};
    fn warm() -> Snapshot {
        let (state, _) = pair();
        evaluate_in_group(
            &state,
            &[55; 16],
            Operation::SendBound {
                binding: route(55),
                body: b"public warm".to_vec(),
            },
        )
        .unwrap()
        .prepared
        .next
    }
    #[test]
    fn equal_bytes_in_new_signing_row_cannot_authorize_successor_rebinding() {
        let mut state = warm();
        let source = read_operation_signer(&state, &state.provider().unwrap()).unwrap();
        let cached = state.signer_hint.lock().unwrap().take().unwrap();
        state
            .kv
            .insert(cached.row.key.clone(), cached.row.value.to_vec().into());
        state.bind_signer_hint(cached.row, &source, cached.prepared);
        assert!(state.signer_hint.lock().unwrap().is_none());
    }
    #[test]
    fn mismatched_profile_metadata_cannot_reuse_a_key() {
        let state = warm();
        let provider = state.provider().unwrap();
        let source = read_operation_signer(&state, &provider).unwrap();
        state.signer_hint.lock().unwrap().as_mut().unwrap().profile = "different profile";
        assert!(state
            .take_signer_hint(&provider, &source)
            .unwrap()
            .is_none());
    }
}

#[cfg(test)]
mod owner_rebind_test {
    use super::*;
    #[test]
    fn unchanged_signing_row_cannot_carry_key_into_changed_owner_identity() {
        let mut state = Snapshot::bootstrap(b"public identity one").unwrap();
        let source = read_operation_signer(&state, &state.provider().unwrap()).unwrap();
        let row = SignerRow::read(&state, &source).unwrap();
        let signer = source.operation_signer();
        signer.sign(b"public dummy").unwrap();
        let prepared = signer.into_prepared_key().unwrap();
        state.identity = b"public identity two".to_vec();
        state.bind_signer_hint(row, &source, prepared);
        assert!(state.signer_hint.lock().unwrap().is_none());
    }
}

#[cfg(test)]
mod lease_work_tests {
    use super::*;
    use crate::selected_group_tests::{encoded, pair, route};
    fn counters() -> (usize, usize) {
        (
            ROW_LOOKUPS.with(|n| n.get()),
            PROVIDER_READS.with(|n| n.get()),
        )
    }
    fn cold(state: &Snapshot) -> Snapshot {
        Snapshot::decode_secret(&encoded(state)).unwrap()
    }
    fn send(state: &Snapshot) -> GroupPrepared {
        evaluate_in_group(
            state,
            &[55; 16],
            Operation::SendBound {
                binding: route(55),
                body: b"public lease dummy".to_vec(),
            },
        )
        .unwrap()
    }
    #[test]
    fn cold_receive_and_select_add_no_row_lookup_or_provider_lock() {
        let (a, b) = pair();
        let a = cold(&a);
        let b = cold(&b);
        let sent = send(&a);
        let before = counters();
        let received = evaluate_in_group(
            &b,
            &[55; 16],
            Operation::ReceiveBound {
                binding: sent.effective_binding.unwrap(),
                wire: sent.prepared.wire.unwrap(),
            },
        )
        .unwrap()
        .prepared;
        assert!(received.plaintext.as_deref() == Some(b"public lease dummy".as_slice()));
        assert!(counters() == before);
        assert!(received.next.signer_hint.lock().unwrap().is_none());
        let selected = evaluate(&a, Operation::SelectGroup(vec![55; 16])).unwrap();
        assert!(counters() == before);
        assert!(selected.next.signer_hint.lock().unwrap().is_none());
        println!("sdk25_cold_receive additional_row_lookups=0 additional_provider_locks=0");
    }
    #[test]
    fn cold_sign_builds_row_once_and_hits_move_original_proof_without_lookup() {
        let (a, _) = pair();
        let a = cold(&a);
        let before = counters();
        let first = send(&a).prepared.next;
        assert!(counters() == (before.0 + 1, before.1));
        let row = first
            .signer_hint
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .row
            .value
            .clone();
        let before = counters();
        let second = send(&first).prepared.next;
        assert!(counters() == (before.0, before.1 + 1));
        assert!(second
            .signer_hint
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .row
            .value
            .ptr_eq(&row));
        let before = counters();
        let carried = evaluate(&second, Operation::SelectGroup(vec![55; 16]))
            .unwrap()
            .next;
        assert!(counters() == (before.0, before.1 + 1));
        assert!(carried
            .signer_hint
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .row
            .value
            .ptr_eq(&row));
        println!("sdk25_hit additional_row_lookups=0 actual_provider_locks=1 original_row_preserved=true");
    }
    #[test]
    fn empty_or_poisoned_slot_skips_provider_lock_but_present_hit_checks_poison() {
        let (a, _) = pair();
        let a = cold(&a);
        let provider = a.provider().unwrap();
        let source = read_operation_signer(&a, &provider).unwrap();
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = provider.storage().values.write().unwrap();
            panic!("public provider poison");
        }));
        let before = counters();
        assert!(a.take_signer_hint(&provider, &source).unwrap().is_none());
        assert!(counters() == before);
        let warm = send(&a).prepared.next;
        let provider = warm.provider().unwrap();
        let source = read_operation_signer(&warm, &provider).unwrap();
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = provider.storage().values.write().unwrap();
            panic!("public provider poison");
        }));
        let before = counters();
        assert!(matches!(
            warm.take_signer_hint(&provider, &source),
            Err(Error::StateUnavailable)
        ));
        assert!(counters() == (before.0, before.1 + 1));
        assert!(warm.signer_hint.lock().unwrap().is_none());
        let warm = send(&a).prepared.next;
        let slot = warm.signer_hint.clone();
        let provider = warm.provider().unwrap();
        let source = read_operation_signer(&warm, &provider).unwrap();
        let _ = std::panic::catch_unwind(|| {
            let _guard = slot.lock().unwrap();
            panic!("public slot poison");
        });
        let before = counters();
        assert!(warm.take_signer_hint(&provider, &source).unwrap().is_none());
        assert!(counters() == before);
    }
    #[test]
    fn changed_row_misses_and_consumed_lease_cannot_rebind_replaced_row() {
        let (a, _) = pair();
        let mut state = send(&cold(&a)).prepared.next;
        let provider = state.provider().unwrap();
        let source = read_operation_signer(&state, &provider).unwrap();
        let lease = state.take_signer_hint(&provider, &source).unwrap().unwrap();
        let (row, key) = lease.into_parts();
        state.kv.insert(row.key.clone(), row.value.to_vec().into());
        state.bind_signer_hint(row, &source, key);
        assert!(state.signer_hint.lock().unwrap().is_none());
        let mut state = send(&state).prepared.next;
        let source = read_operation_signer(&state, &state.provider().unwrap()).unwrap();
        // Replace the actual serialized row in Snapshot, preserving equal bytes.
        let row = SignerRow::read(&state, &source).unwrap();
        state.kv.insert(row.key.clone(), row.value.to_vec().into());
        let before = counters();
        assert!(state
            .take_signer_hint(&state.provider().unwrap(), &source)
            .unwrap()
            .is_none());
        assert!(counters() == (before.0, before.1 + 1));
    }
}

/*
 * chrono-protocol
 * group_hint.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Optional snapshot-lifetime owned decoded group. Never serialization authority.
use super::*;
use std::sync::Mutex;

pub(super) type GroupHint = Arc<Mutex<Option<CachedGroup>>>;

pub(super) struct CachedGroup {
    map: SharedMap,
    id: Vec<u8>,
    identity: Vec<u8>,
    signature_public: Vec<u8>,
    peer_identity: Option<Vec<u8>>,
    peer_signature: Option<Vec<u8>>,
    group: MlsGroup,
}

pub(super) fn empty() -> GroupHint {
    Arc::new(Mutex::new(None))
}

impl Snapshot {
    /// This fallback is deliberately separate from the read-only group loader.
    pub(super) fn group_for_operation(&self, provider: &ProfileProvider) -> Result<MlsGroup> {
        // Never hold the lock while loading, checking credentials or doing crypto.
        let cached = self.group_hint.lock().ok().and_then(|mut slot| slot.take());
        // The caller's actual provider must still be the exact same overlay.
        // Release this read guard before either returning the group or loading.
        // Upstream storage uses unwrap on poisoned locks: reject before calling it.
        let provider_matches = {
            let map = provider
                .storage()
                .values
                .read()
                .map_err(|_| Error::StateUnavailable)?;
            self.kv.ptr_eq(&map)
        };
        if let Some(cached) = cached {
            if provider_matches
                && cached.map.ptr_eq(&self.kv)
                && self.group_id.as_deref() == Some(cached.id.as_slice())
                && cached.identity == self.identity
                && cached.signature_public == self.signature_public
                && cached.peer_identity == self.peer_identity
                && cached.peer_signature == self.peer_signature
                && cached.group.ciphersuite() == SUITE
            {
                #[cfg(test)]
                HITS.with(|n| n.set(n.get() + 1));
                return Ok(cached.group);
            }
        }
        self.group(provider)
    }

    pub(super) fn bind_group_hint(&mut self, mut group: MlsGroup) {
        // MlsGroup::load starts with empty ephemeral AAD. Preserve that behavior.
        group.set_aad(Vec::new());
        self.group_hint = Arc::new(Mutex::new(Some(CachedGroup {
            map: self.kv.clone(),
            id: group.group_id().as_slice().to_vec(),
            identity: self.identity.clone(),
            signature_public: self.signature_public.clone(),
            peer_identity: self.peer_identity.clone(),
            peer_signature: self.peer_signature.clone(),
            group,
        })));
    }
}

#[cfg(test)]
thread_local! {
    pub(super) static LOADS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

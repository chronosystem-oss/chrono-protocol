/*
 * chrono-protocol
 * lib.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Isolated feasibility core. No app, HTTP, production keys or production DB.
//! Snapshots contain secrets: never log, send to the relay, or check in fixtures.
#![forbid(unsafe_code)]

use openmls::prelude::tls_codec::{Deserialize as _, Serialize as _};
use openmls::prelude::*;
use openmls_basic_credential::SignatureKeyPair;
pub mod activation;
pub mod binding;
mod compact_snapshot;
#[cfg(test)]
mod compact_snapshot_tests;
mod group_hint;
#[cfg(test)]
mod group_hint_tests;
pub mod pairwise;
pub mod pairwise_transition;
pub mod partition;
#[cfg(test)]
mod partition_tests;
mod profile_provider;
pub mod report_tag;
pub mod roster;
pub mod safety_number;
pub mod sealed;
pub mod sealed_token;
mod selected_group;
#[cfg(test)]
mod selected_group_tests;
mod signer_hint;
#[cfg(test)]
mod signer_hint_tests;
#[cfg(test)]
mod stored_value_view;
#[cfg(test)]
mod value_format_tests;
use binding::{AttachmentManifest, CredentialBinding, MessageControl, RoutingBinding};
use openmls_memory_storage::SharedMap;
use openmls_traits::signatures::Signer;
use openmls_traits::storage::StorageProvider;
use openmls_traits::OpenMlsProvider;
use profile_provider::ProfileProvider;
pub use selected_group::{
    evaluate_in_group, export_secret_in_group, GroupPrepared, EXPORT_LENGTH, MAX_EXPORT_CONTEXT,
    MAX_EXPORT_LABEL,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
// openmls uses web_time on wasm32 (config.rs:30-33), where std::time::SystemTime::now() has no implementation.
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime as ClockTime, UNIX_EPOCH as CLOCK_EPOCH};
#[cfg(target_arch = "wasm32")]
use web_time::{SystemTime as ClockTime, UNIX_EPOCH as CLOCK_EPOCH};

/// ML-KEM-768 + X25519 hybrid KEM (HPKE 0x647a), AES-128-GCM, SHA-256, Ed25519:
/// draft-ietf-mls-pq-ciphersuites-07 code point 0x0010 (vendor/openmls_traits patch).
const SUITE: Ciphersuite = Ciphersuite::MLS_128_MLKEM768X25519_AES128GCM_SHA256_Ed25519;
/// Every pairwise wire, KeyPackages and roster application messages. The Commits and
/// Welcomes of roster groups have their own bound, `roster::MAX_ROSTER_WIRE`.
const MAX_WIRE: usize = 1024 * 1024;

/// Leaf capabilities advertise exactly the one supported suite. OpenMLS lists the PQ
/// suites in its default capabilities only behind its own feature flag, which is not
/// enabled here (it would pull unrelated optional providers into the lock file).
fn leaf_capabilities() -> Capabilities {
    Capabilities::builder().ciphersuites(vec![SUITE]).build()
}
const MAX_BODY: usize = 64 * 1024;

/// Two-member and roster groups one device may hold together. A whole state of this many
/// groups is above `MAX_SNAPSHOT`: hosts beyond a few hundred groups store the state in
/// parts (`partition`) and pass only the parts an operation needs.
pub const MAX_CONVERSATIONS: usize = 2048;

/// These limits are PoC budgets, not a finalized product profile.
/// Counted as JSON. One busy group of `roster::MAX_ROSTER_MEMBERS` needs about half of it;
/// a state above the bound could not receive anything any more. JSON spends at least two
/// characters on a byte, so the compact form stays below the 32 MiB the bindings accept.
#[cfg(not(feature = "large-roster"))]
const MAX_SNAPSHOT: usize = 64 * 1024 * 1024;
#[cfg(feature = "large-roster")]
const MAX_SNAPSHOT: usize = 1024 * 1024 * 1024;
type SharedSnapshotValues = SharedMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    StateUnavailable,
    CryptoRejected,
    UnexpectedMembers,
    UnsupportedControl,
    RevisionConflict,
    InjectedCommitFailure,
}

pub type Result<T> = std::result::Result<T, Error>;

fn roster_pins_empty(pins: &Arc<Vec<roster::RosterPin>>) -> bool {
    pins.is_empty()
}

/// Owned secret state, intentionally without Debug. Native storage must encrypt it.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub revision: u64,
    identity: Vec<u8>,
    signature_public: Vec<u8>,
    group_id: Option<Vec<u8>>,
    peer_identity: Option<Vec<u8>>,
    peer_signature: Option<Vec<u8>>,
    kv: SharedSnapshotValues,
    #[serde(default)]
    known_groups: Arc<Vec<GroupPin>>,
    /// Multi-member groups (roster.rs). Omitted when empty, so pairwise-only
    /// states keep their exact previous encoding.
    #[serde(default, skip_serializing_if = "roster_pins_empty")]
    rosters: Arc<Vec<roster::RosterPin>>,
    #[serde(skip)]
    known_groups_json_len: Option<usize>,
    #[serde(skip)]
    group_hint: group_hint::GroupHint,
    #[serde(skip)]
    signer_hint: signer_hint::SignerHint,
    /// Assembled from parts (partition.rs): parts not passed in are absent, not lost.
    #[serde(skip)]
    partial_parts: bool,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupPin {
    group_id: Vec<u8>,
    peer_identity: Vec<u8>,
    peer_signature: Vec<u8>,
}

/// Output is provisional until native state/history/outbox commit succeeds.
pub struct Prepared {
    pub expected_revision: u64,
    pub epoch: Option<u64>,
    pub next: Snapshot,
    pub wire: Option<Vec<u8>>,
    pub welcome: Option<Vec<u8>>,
    pub plaintext: Option<Vec<u8>>,
    pub attachments: Option<Vec<AttachmentManifest>>,
    pub control: Option<MessageControl>,
    /// The verified sender report tag of a received text message: (nonce, signature).
    pub report: Option<(Vec<u8>, Vec<u8>)>,
}

pub enum Operation {
    KeyPackage,
    Open {
        group_id: Vec<u8>,
        peer_identity: Vec<u8>,
        key_package: Vec<u8>,
    },
    Join {
        group_id: Vec<u8>,
        peer_identity: Vec<u8>,
        welcome: Vec<u8>,
    },
    MergeAcceptedCommit,
    ClearClosedCommit,
    Send(Vec<u8>),
    Receive(Vec<u8>),
    ReceiveControl(Vec<u8>),
    SendBound {
        binding: RoutingBinding,
        body: Vec<u8>,
    },
    SendBoundAttachments {
        binding: RoutingBinding,
        body: Vec<u8>,
        attachments: Vec<AttachmentManifest>,
    },
    SendBoundControl {
        binding: RoutingBinding,
        body: Vec<u8>,
        attachments: Vec<AttachmentManifest>,
        control: MessageControl,
    },
    ReceiveBound {
        binding: RoutingBinding,
        wire: Vec<u8>,
    },
    Update,
    SelectGroup(Vec<u8>),
}

impl Drop for Operation {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        let body = match self {
            Self::Send(body)
            | Self::SendBound { body, .. }
            | Self::SendBoundAttachments { body, .. }
            | Self::SendBoundControl { body, .. } => body,
            Self::KeyPackage
            | Self::Open { .. }
            | Self::Join { .. }
            | Self::MergeAcceptedCommit
            | Self::ClearClosedCommit
            | Self::Receive(_)
            | Self::ReceiveControl(_)
            | Self::ReceiveBound { .. }
            | Self::Update
            | Self::SelectGroup(_) => return,
        };
        body.as_mut_slice().zeroize();
        body.spare_capacity_mut().zeroize();
        #[cfg(test)]
        OPERATION_WIPE.with(|probe| probe.set((probe.get().0 + 1, body.iter().all(|b| *b == 0))));
    }
}
#[cfg(test)]
std::thread_local! { static OPERATION_WIPE: std::cell::Cell<(usize,bool)> = const {std::cell::Cell::new((0,false))}; }

fn inspect_pin(provider: &ProfileProvider, pin: &GroupPin) -> Result<GroupInspection> {
    if pin.group_id.len() != 16 || pin.group_id.iter().all(|value| *value == 0) {
        return Err(Error::InvalidInput);
    }
    let group = MlsGroup::load(provider.storage(), &GroupId::from_slice(&pin.group_id))
        .map_err(|_| Error::StateUnavailable)?
        .ok_or(Error::StateUnavailable)?;
    Ok(GroupInspection {
        group_id: pin.group_id.clone(),
        epoch: group.epoch().as_u64(),
        pending_commit: group.pending_commit().is_some(),
    })
}

impl Snapshot {
    pub fn public_identity(&self) -> (&[u8], &[u8]) {
        (&self.identity, &self.signature_public)
    }

    /// Signs only the fixed enrollment domain bound to this exact key/identity.
    pub fn sign_enrollment(&self, content: &[u8]) -> Result<Vec<u8>> {
        binding::validate_enrollment_content(content, &self.identity, &self.signature_public)?;
        self.sign_validated(content)
    }

    /// Co-signs the owned pairwise Account only in its fixed registration
    /// domain. It cannot export the authority key or mutate provider state.
    pub fn sign_pairwise_identity(
        &self,
        request: &pairwise::PairwiseIdentitySignRequest,
    ) -> Result<Vec<u8>> {
        let content = pairwise::validated_content(request, &self.identity, &self.signature_public)?;
        self.sign_validated(&content)
    }

    /// Signs one participant's consent to the exact typed transition plan.
    /// Old ratchet private-state ownership is a separate native/runtime check.
    pub fn sign_pairwise_transition(
        &self,
        request: &pairwise_transition::PairwiseTransitionSignRequest,
    ) -> Result<Vec<u8>> {
        let content = pairwise_transition::validated_content(
            request,
            &self.identity,
            &self.signature_public,
        )?;
        self.sign_validated(&content)
    }

    pub fn sign_activation_ownership(
        &self,
        request: &activation::OwnershipSignRequest,
    ) -> Result<Vec<u8>> {
        activation::validate_ownership(request, &self.identity, &self.signature_public)?;
        self.sign_validated(&request.challenge)
    }

    pub fn sign_activation_finalize(
        &self,
        request: &activation::FinalizeSignRequest,
    ) -> Result<Vec<u8>> {
        activation::validate_finalize(request, &self.identity, &self.signature_public)?;
        self.sign_validated(&request.challenge)
    }

    pub fn sign_key_confirmation(
        &self,
        request: &activation::KeyConfirmationRequest,
    ) -> Result<Vec<u8>> {
        if request.credential != self.identity || request.public_key != self.signature_public {
            return Err(Error::InvalidInput);
        }
        self.sign_validated(&request.signing_content()?)
    }

    pub fn sign_history_blob_grant(
        &self,
        request: &activation::HistoryBlobGrantRequest,
    ) -> Result<Vec<u8>> {
        if request.credential != self.identity || request.public_key != self.signature_public {
            return Err(Error::InvalidInput);
        }
        self.sign_validated(&request.signing_content()?)
    }

    fn sign_validated(&self, content: &[u8]) -> Result<Vec<u8>> {
        let provider = self.provider()?;
        let signer = SignatureKeyPair::read(
            provider.storage(),
            &self.signature_public,
            SUITE.signature_algorithm(),
        )
        .ok_or(Error::StateUnavailable)?;
        if signer.signature_scheme() != SUITE.signature_algorithm()
            || signer.public() != self.signature_public.as_slice()
        {
            return Err(Error::StateUnavailable);
        }
        signer
            .operation_signer()
            .sign(content)
            .map_err(|_| Error::CryptoRejected)
    }
    pub fn bootstrap(identity: &[u8]) -> Result<Self> {
        if identity.is_empty() || identity.len() > 256 {
            return Err(Error::InvalidInput);
        }
        let provider = ProfileProvider::default();
        let signer = SignatureKeyPair::new(SUITE.signature_algorithm())
            .map_err(|_| Error::CryptoRejected)?;
        signer
            .store(provider.storage())
            .map_err(|_| Error::CryptoRejected)?;
        Ok(Self {
            revision: 0,
            identity: identity.to_vec(),
            signature_public: signer.to_public_vec(),
            group_id: None,
            peer_identity: None,
            peer_signature: None,
            kv: export(provider)?,
            known_groups: Arc::new(Vec::new()),
            rosters: Arc::new(Vec::new()),
            known_groups_json_len: Some(2),
            group_hint: group_hint::empty(),
            signer_hint: signer_hint::empty(),
            partial_parts: false,
        })
    }

    /// A secret blob for local encrypted storage/FFI only. Not a backup format.
    ///
    /// Written in two passes into one allocation of the exact length: a growing
    /// buffer would free earlier copies of the private keys in `kv` unwiped.
    pub fn encode_secret(&self) -> Result<Vec<u8>> {
        struct ByteCount(usize);
        impl std::io::Write for ByteCount {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0 = self
                    .0
                    .checked_add(bytes.len())
                    .ok_or(std::io::ErrorKind::OutOfMemory)?;
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut count = ByteCount(0);
        serde_json::to_writer(&mut count, self).map_err(|_| Error::InvalidInput)?;
        if count.0 > MAX_SNAPSHOT {
            return Err(Error::InvalidInput);
        }
        let mut bytes = Vec::with_capacity(count.0);
        if serde_json::to_writer(&mut bytes, self).is_err() || bytes.len() != count.0 {
            zeroize::Zeroize::zeroize(&mut bytes);
            return Err(Error::InvalidInput);
        }
        Ok(bytes)
    }

    /// Explicit opt-in local codec. The default JSON/FFI writer is unchanged.
    pub fn encode_compact_secret(&self) -> Result<Vec<u8>> {
        compact_snapshot::encode(self)
    }

    // Same JSON representation and bound as encode_secret, without allocating
    // a full serialized secret merely to discard it before the host commit.
    // Everything but kv: the legacy size with an empty kv array counted as 0.
    fn fixed_encoded_size(&self) -> Result<usize> {
        let mut metadata = self.clone();
        metadata.kv = SharedMap::default();
        metadata.known_groups = Arc::new(Vec::new());
        let meta_len = serde_json::to_vec(&metadata)
            .map_err(|_| Error::InvalidInput)?
            .len();
        let pins_len = match self.known_groups_json_len {
            Some(value) => value,
            None => serde_json::to_vec(&self.known_groups)
                .map_err(|_| Error::InvalidInput)?
                .len(),
        };
        meta_len
            .checked_sub(4)
            .and_then(|n| n.checked_add(pins_len))
            .ok_or(Error::InvalidInput)
    }

    /// Exact legacy JSON size, counting every value byte.
    fn encoded_size(&self) -> Result<usize> {
        let size = self
            .fixed_encoded_size()?
            .checked_add(self.kv.json_array_len().ok_or(Error::InvalidInput)?)
            .ok_or(Error::InvalidInput)?;
        if size > MAX_SNAPSHOT {
            return Err(Error::InvalidInput);
        }
        Ok(size)
    }
    fn refresh_known_groups_json_len(&mut self) -> Result<()> {
        self.known_groups_json_len = Some(
            serde_json::to_vec(&self.known_groups)
                .map_err(|_| Error::InvalidInput)?
                .len(),
        );
        Ok(())
    }
    /// Same accept/reject decision as `encoded_size() <= MAX_SNAPSHOT`. The kv
    /// bound decides without reading values; only a bound above the limit
    /// counts the exact size.
    fn validate_encoded_size(&self) -> Result<()> {
        self.kv
            .json_array_len_within(self.fixed_encoded_size()?, MAX_SNAPSHOT)
            .map(|_| ())
            .ok_or(Error::InvalidInput)
    }

    pub fn decode_secret(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_SNAPSHOT {
            return Err(Error::InvalidInput);
        }
        if compact_snapshot::has_magic(bytes) {
            return compact_snapshot::decode(bytes);
        }
        let state: Self = serde_json::from_slice(bytes).map_err(|_| Error::InvalidInput)?;
        state.validate_decoded()
    }

    /// The legacy selected group, if any (hosts passing parts include its part
    /// for operations that use it).
    pub fn selected_group_id(&self) -> Option<&[u8]> {
        self.group_id.as_deref()
    }

    fn validate_decoded(self) -> Result<Self> {
        self.validate_decoded_loading(true)
    }

    /// `load_selected == false` is only for a partial state assembled from parts
    /// without the selected group's part; that group is checked when it is used.
    fn validate_decoded_loading(mut self, load_selected: bool) -> Result<Self> {
        let state = &mut self;
        if state.identity.is_empty()
            || state.identity.len() > 256
            || state.known_groups.len() > MAX_CONVERSATIONS
        {
            return Err(Error::InvalidInput);
        }
        let mut ids = std::collections::BTreeSet::new();
        for pin in state.known_groups.iter() {
            let own = CredentialBinding::decode(&state.identity)?;
            let peer = CredentialBinding::decode(&pin.peer_identity)?;
            if pin.group_id.len() != 16
                || pin.group_id.iter().all(|b| *b == 0)
                || !ids.insert(pin.group_id.as_slice())
                || pin.peer_signature.len() != 32
                || own.environment != peer.environment
                || own.account == peer.account
            {
                return Err(Error::InvalidInput);
            }
        }
        if !state.known_groups.is_empty() {
            let pin = state
                .known_groups
                .iter()
                .find(|pin| Some(pin.group_id.as_slice()) == state.group_id.as_deref())
                .ok_or(Error::InvalidInput)?;
            if Some(pin.peer_identity.as_slice()) != state.peer_identity.as_deref()
                || Some(pin.peer_signature.as_slice()) != state.peer_signature.as_deref()
            {
                return Err(Error::InvalidInput);
            }
        }
        roster::validate_pins(state)?;
        let provider = state.provider()?;
        let validated_group = if state.group_id.is_some() && load_selected {
            Some(state.group(&provider)?)
        } else {
            None
        };
        state.refresh_known_groups_json_len()?;
        state.group_hint = group_hint::empty();
        state.signer_hint = signer_hint::empty();
        if let Some(group) = validated_group {
            state.bind_group_hint(group);
        }
        Ok(self)
    }

    fn provider(&self) -> Result<ProfileProvider> {
        let provider = ProfileProvider::default();
        let mut values = provider
            .storage()
            .values
            .write()
            .map_err(|_| Error::StateUnavailable)?;
        *values = self.kv.clone();
        drop(values);
        Ok(provider)
    }

    fn group(&self, provider: &ProfileProvider) -> Result<MlsGroup> {
        #[cfg(test)]
        group_hint::LOADS.with(|n| n.set(n.get() + 1));
        let id = self.group_id.as_deref().ok_or(Error::StateUnavailable)?;
        let group = MlsGroup::load(provider.storage(), &GroupId::from_slice(id))
            .map_err(|_| Error::StateUnavailable)?
            .ok_or(Error::StateUnavailable)?;
        if group.ciphersuite() != SUITE {
            return Err(Error::CryptoRejected);
        }
        Ok(group)
    }

    pub fn epoch(&self) -> Result<u64> {
        Ok(self.group(&self.provider()?)?.epoch().as_u64())
    }

    /// Read-only inventory of the complete native registry. Application GC
    /// must bind this inventory to the exact provider bytes/revision and prove
    /// drain/materialization separately; enumeration is not deletion authority.
    pub fn inspect_groups(&self) -> Result<(u64, Vec<GroupInspection>)> {
        if self.known_groups.len() > MAX_CONVERSATIONS {
            return Err(Error::InvalidInput);
        }
        let provider = self.provider()?;
        let mut groups = Vec::with_capacity(self.known_groups.len());
        for pin in self.known_groups.iter() {
            groups.push(inspect_pin(&provider, pin)?);
        }
        groups.sort_by(|left, right| left.group_id.cmp(&right.group_id));
        if groups
            .windows(2)
            .any(|pair| matches!(pair, [a, b] if a.group_id == b.group_id))
        {
            return Err(Error::InvalidInput);
        }
        Ok((self.revision, groups))
    }

    /// [`Self::inspect_groups`] for one two-member group, read from that group alone: a host
    /// that stores the state in parts passes the core and this group's part. A group that is
    /// not pinned, or whose part was not passed, is `StateUnavailable`.
    pub fn inspect_group(&self, group_id: &[u8]) -> Result<(u64, GroupInspection)> {
        let pin = self
            .known_groups
            .iter()
            .find(|pin| pin.group_id == group_id)
            .ok_or(Error::StateUnavailable)?;
        Ok((self.revision, inspect_pin(&self.provider()?, pin)?))
    }

    /// KeyPackages whose private init and leaf keys are still stored: published
    /// packages that no Welcome has consumed yet, including expired ones. Sorted by
    /// reference. The host reconciles this with its delivery service's records.
    pub fn inspect_key_packages(&self) -> Result<(u64, Vec<KeyPackageInspection>)> {
        let provider = self.provider()?;
        let mut packages = Vec::new();
        for reference in self.stored_key_package_refs()? {
            let bundle: KeyPackageBundle = StorageProvider::<
                { openmls_traits::storage::CURRENT_VERSION },
            >::key_package(
                provider.storage(), &reference
            )
            .map_err(|_| Error::StateUnavailable)?
            .ok_or(Error::StateUnavailable)?;
            let lifetime = bundle.key_package().life_time();
            packages.push(KeyPackageInspection {
                key_package_ref: reference.as_slice().to_vec(),
                not_before: lifetime.not_before(),
                not_after: lifetime.not_after(),
            });
        }
        packages.sort_by(|left, right| left.key_package_ref.cmp(&right.key_package_ref));
        Ok((self.revision, packages))
    }

    /// Deletes the private keys of KeyPackages the host no longer offers (consumed
    /// elsewhere, expired or withdrawn). Every reference must be stored, unique and
    /// 32 bytes, and the state must still be at `expected_revision`; otherwise nothing
    /// is deleted. A Welcome for a discarded package can no longer be joined. Returns
    /// a prepared copy; the host publishes it atomically.
    pub fn discard_key_packages(&self, request: &KeyPackageDiscardRequest) -> Result<Self> {
        let refs = &request.key_package_refs;
        if refs.is_empty()
            || refs.len() > MAX_KEY_PACKAGE_DISCARD
            || refs.iter().any(|reference| reference.len() != 32)
        {
            return Err(Error::InvalidInput);
        }
        let mut sorted: Vec<&Vec<u8>> = refs.iter().collect();
        sorted.sort();
        if sorted
            .windows(2)
            .any(|pair| matches!(pair, [a, b] if a == b))
        {
            return Err(Error::InvalidInput);
        }
        if request.expected_revision != self.revision {
            return Err(Error::RevisionConflict);
        }
        let provider = self.provider()?;
        let stored = self.stored_key_package_refs()?;
        for bytes in refs {
            let reference = stored
                .iter()
                .find(|reference| reference.as_slice() == bytes.as_slice())
                .ok_or(Error::StateUnavailable)?;
            StorageProvider::<{ openmls_traits::storage::CURRENT_VERSION }>::delete_key_package(
                provider.storage(),
                reference,
            )
            .map_err(|_| Error::StateUnavailable)?;
        }
        let mut next = self.clone();
        next.group_hint = group_hint::empty();
        next.signer_hint = signer_hint::empty();
        next.kv = export(provider)?;
        next.revision = self
            .revision
            .checked_add(1)
            .ok_or(Error::RevisionConflict)?;
        next.validate_encoded_size()?;
        Ok(next)
    }

    /// References from the storage keys `KeyPackage` + JSON reference + version
    /// (openmls_memory_storage). A key of another shape fails closed.
    fn stored_key_package_refs(&self) -> Result<Vec<KeyPackageRef>> {
        let version = openmls_traits::storage::CURRENT_VERSION.to_be_bytes();
        let mut refs = Vec::new();
        for key in self.kv.keys() {
            let Some(rest) = key.strip_prefix(KEY_PACKAGE_STORAGE_LABEL) else {
                continue;
            };
            let json = rest.strip_suffix(&version).ok_or(Error::StateUnavailable)?;
            refs.push(
                serde_json::from_slice::<KeyPackageRef>(json)
                    .map_err(|_| Error::StateUnavailable)?,
            );
        }
        Ok(refs)
    }

    /// Application code must first prove that this group is retired, fully
    /// materialized and drained. Native code additionally checks exact epoch,
    /// both stored pins, and no pending Commit before using the SDK deletion.
    /// This only returns a prepared copy; native DB publication remains atomic.
    pub fn retire_group(&self, request: &GroupRetirementRequest) -> Result<Self> {
        if request.group_id.len() != 16
            || request.replacement_group_id.len() != 16
            || request.group_id == request.replacement_group_id
            || request.expected_epoch == 0
        {
            return Err(Error::InvalidInput);
        }
        if !self
            .known_groups
            .iter()
            .any(|pin| pin.group_id == request.group_id)
        {
            return Err(Error::StateUnavailable);
        }
        let replacement = self
            .known_groups
            .iter()
            .find(|pin| pin.group_id == request.replacement_group_id)
            .ok_or(Error::StateUnavailable)?
            .clone();
        let provider = self.provider()?;
        let old_id = GroupId::from_slice(&request.group_id);
        let mut old = MlsGroup::load(provider.storage(), &old_id)
            .map_err(|_| Error::StateUnavailable)?
            .ok_or(Error::StateUnavailable)?;
        let current = MlsGroup::load(
            provider.storage(),
            &GroupId::from_slice(&replacement.group_id),
        )
        .map_err(|_| Error::StateUnavailable)?
        .ok_or(Error::StateUnavailable)?;
        if old.epoch().as_u64() != request.expected_epoch
            || old.pending_commit().is_some()
            || current.pending_commit().is_some()
        {
            return Err(Error::RevisionConflict);
        }
        old.delete(provider.storage())
            .map_err(|_| Error::StateUnavailable)?;
        remove_past_epochs(&provider, old_id.as_slice())?;
        if MlsGroup::load(provider.storage(), &old_id)
            .map_err(|_| Error::StateUnavailable)?
            .is_some()
        {
            return Err(Error::StateUnavailable);
        }
        let mut next = self.clone();
        next.group_hint = group_hint::empty();
        next.signer_hint = signer_hint::empty();
        Arc::make_mut(&mut next.known_groups).retain(|pin| pin.group_id != request.group_id);
        next.refresh_known_groups_json_len()?;
        next.group_id = Some(replacement.group_id);
        next.peer_identity = Some(replacement.peer_identity);
        next.peer_signature = Some(replacement.peer_signature);
        next.kv = export(provider)?;
        next.revision = self
            .revision
            .checked_add(1)
            .ok_or(Error::RevisionConflict)?;
        next.validate_encoded_size()?;
        Ok(next)
    }

    /// The host must prove that the exact Open attempt was formally closed,
    /// never accepted, and commit its tombstone with these prepared bytes.
    /// Epoch zero alone is not authority: an accepted, unmerged Open has the
    /// same shape. This primitive never performs network or DB publication.
    pub fn discard_unopened_group(&self, request: &UnopenedGroupDiscardRequest) -> Result<Self> {
        if request.group_id.len() != 16 || request.group_id.iter().all(|value| *value == 0) {
            return Err(Error::InvalidInput);
        }
        if self.revision != request.expected_revision {
            return Err(Error::RevisionConflict);
        }
        if !self
            .known_groups
            .iter()
            .any(|pin| pin.group_id == request.group_id)
        {
            return Err(Error::StateUnavailable);
        }
        let provider = self.provider()?;
        let id = GroupId::from_slice(&request.group_id);
        let mut group = MlsGroup::load(provider.storage(), &id)
            .map_err(|_| Error::StateUnavailable)?
            .ok_or(Error::StateUnavailable)?;
        let members: Vec<_> = group.members().collect();
        if group.epoch().as_u64() != 0
            || group.pending_commit().is_none()
            || !matches!(
                members.as_slice(),
                [member] if member.credential.serialized_content() == self.identity
                    && member.signature_key == self.signature_public
            )
        {
            return Err(Error::RevisionConflict);
        }
        group
            .delete(provider.storage())
            .map_err(|_| Error::StateUnavailable)?;
        remove_past_epochs(&provider, id.as_slice())?;
        if MlsGroup::load(provider.storage(), &id)
            .map_err(|_| Error::StateUnavailable)?
            .is_some()
        {
            return Err(Error::StateUnavailable);
        }
        let mut next = self.clone();
        next.group_hint = group_hint::empty();
        next.signer_hint = signer_hint::empty();
        Arc::make_mut(&mut next.known_groups).retain(|pin| pin.group_id != request.group_id);
        next.refresh_known_groups_json_len()?;
        if next.group_id.as_deref() == Some(request.group_id.as_slice()) {
            let selected = next
                .known_groups
                .iter()
                .min_by(|a, b| a.group_id.cmp(&b.group_id));
            next.group_id = selected.map(|pin| pin.group_id.clone());
            next.peer_identity = selected.map(|pin| pin.peer_identity.clone());
            next.peer_signature = selected.map(|pin| pin.peer_signature.clone());
        }
        next.kv = export(provider)?;
        next.revision = self
            .revision
            .checked_add(1)
            .ok_or(Error::RevisionConflict)?;
        next.validate_encoded_size()?;
        Ok(next)
    }

    /// Tests compare in memory; never write this value to logs or telemetry.
    pub fn epoch_authenticator(&self) -> Result<Vec<u8>> {
        Ok(self
            .group(&self.provider()?)?
            .epoch_authenticator()
            .as_slice()
            .to_vec())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupInspection {
    pub group_id: Vec<u8>,
    pub epoch: u64,
    pub pending_commit: bool,
}

/// Storage label of KeyPackage bundles in openmls_memory_storage.
const KEY_PACKAGE_STORAGE_LABEL: &[u8] = b"KeyPackage";
/// Most KeyPackages one `discard_key_packages` call may delete.
pub const MAX_KEY_PACKAGE_DISCARD: usize = 1024;

/// One stored, unconsumed KeyPackage (public reference and lifetime only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyPackageInspection {
    pub key_package_ref: Vec<u8>,
    pub not_before: u64,
    pub not_after: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyPackageDiscardRequest {
    pub key_package_refs: Vec<Vec<u8>>,
    pub expected_revision: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupRetirementRequest {
    pub group_id: Vec<u8>,
    pub replacement_group_id: Vec<u8>,
    pub expected_epoch: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnopenedGroupDiscardRequest {
    pub group_id: Vec<u8>,
    pub expected_revision: u64,
}

/// Validates public KeyPackage bytes without importing its private init state.
pub struct VerifiedKeyPackage {
    pub reference: Vec<u8>,
    pub not_before: u64,
    pub not_after: u64,
}

pub fn verify_key_package(bytes: &[u8], identity: &[u8], public_key: &[u8]) -> Result<Vec<u8>> {
    Ok(verify_key_package_metadata(bytes, identity, public_key)?.reference)
}

pub fn verify_key_package_metadata(
    bytes: &[u8],
    identity: &[u8],
    public_key: &[u8],
) -> Result<VerifiedKeyPackage> {
    CredentialBinding::decode(identity)?;
    if bytes.is_empty() || bytes.len() > MAX_WIRE || public_key.len() != 32 {
        return Err(Error::InvalidInput);
    }
    let provider = ProfileProvider::default();
    let package = KeyPackageIn::tls_deserialize_exact(bytes)
        .map_err(|_| Error::InvalidInput)?
        .validate(provider.crypto(), ProtocolVersion::Mls10)
        .map_err(|_| Error::CryptoRejected)?;
    if package.ciphersuite() != SUITE
        || package.leaf_node().credential().serialized_content() != identity
        || package.leaf_node().signature_key().as_slice() != public_key
    {
        return Err(Error::UnexpectedMembers);
    }
    let reference = package
        .hash_ref(provider.crypto())
        .map_err(|_| Error::CryptoRejected)?
        .as_slice()
        .to_vec();
    Ok(VerifiedKeyPackage {
        reference,
        not_before: package.life_time().not_before(),
        not_after: package.life_time().not_after(),
    })
}

/// Directory pins must be supplied before a production Open/Join is evaluated.
pub fn evaluate_pinned(
    base: &Snapshot,
    operation: Operation,
    peer_public_key: &[u8],
) -> Result<Prepared> {
    let own = CredentialBinding::decode(&base.identity)?;
    if peer_public_key.len() != 32 || peer_public_key == base.signature_public {
        return Err(Error::InvalidInput);
    }
    let (group_id, peer_identity) = match &operation {
        Operation::Open {
            group_id,
            peer_identity,
            key_package,
            ..
        } => {
            verify_key_package(key_package, peer_identity, peer_public_key)?;
            (group_id, peer_identity)
        }
        Operation::Join {
            group_id,
            peer_identity,
            ..
        } => (group_id, peer_identity),
        Operation::KeyPackage
        | Operation::MergeAcceptedCommit
        | Operation::ClearClosedCommit
        | Operation::Send(_)
        | Operation::Receive(_)
        | Operation::ReceiveControl(_)
        | Operation::SendBound { .. }
        | Operation::SendBoundAttachments { .. }
        | Operation::SendBoundControl { .. }
        | Operation::ReceiveBound { .. }
        | Operation::Update
        | Operation::SelectGroup(_) => return Err(Error::InvalidInput),
    };
    let peer = CredentialBinding::decode(peer_identity)?;
    if own.environment != peer.environment
        || own.account == peer.account
        || own.device == peer.device
    {
        return Err(Error::UnexpectedMembers);
    }
    if group_id.len() != 16
        || group_id.iter().all(|b| *b == 0)
        || base.known_groups.len() + base.rosters.len() >= MAX_CONVERSATIONS
        || base
            .known_groups
            .iter()
            .any(|pin| &pin.group_id == group_id)
        || base.rosters.iter().any(|pin| &pin.group_id == group_id)
    {
        return Err(Error::InvalidInput);
    }
    let pin = GroupPin {
        group_id: group_id.clone(),
        peer_identity: peer_identity.clone(),
        peer_signature: peer_public_key.to_vec(),
    };
    let mut pinned = base.clone();
    // The installation has one shared provider store. Only its selected group
    // changes; no independent live copy of the init-key inventory is created.
    pinned.group_id = None;
    pinned.peer_identity = None;
    pinned.peer_signature = Some(peer_public_key.to_vec());
    let mut prepared = evaluate(&pinned, operation)?;
    Arc::make_mut(&mut prepared.next.known_groups).push(pin);
    prepared.next.refresh_known_groups_json_len()?;
    prepared.next.validate_encoded_size()?;
    Ok(prepared)
}

fn check_binding(
    base: &Snapshot,
    routing: &binding::ValidatedRouting<'_>,
    sending: bool,
    epoch: u64,
) -> Result<Vec<u8>> {
    let binding = routing.binding();
    let (own, peer) = if sending {
        (&binding.sender_credential, &binding.recipient_credential)
    } else {
        (&binding.recipient_credential, &binding.sender_credential)
    };
    if own != &base.identity
        || Some(peer.as_slice()) != base.peer_identity.as_deref()
        || Some(binding.group_id.as_slice()) != base.group_id.as_deref()
        || base.peer_signature.is_none()
        || (sending && binding.mls_epoch != epoch)
        || (!sending && binding.mls_epoch > epoch)
    {
        return Err(Error::UnexpectedMembers);
    }
    Ok(routing.canonical().to_vec())
}

// Consuming the operation-local provider cannot mutate the caller's snapshot.
// Move its owned buffers instead of making a third full secret-state copy.
/// Sender hiding: an envelope may arrive
/// after a newer Commit, so the message secrets of up to three past epochs are kept,
/// and none longer than seven days. Without this only the current epoch decrypts.
pub(crate) const MAX_PAST_EPOCHS: usize = 3;
pub(crate) const PAST_EPOCH_SECRET_LIFETIME: std::time::Duration =
    std::time::Duration::from_secs(7 * 24 * 60 * 60);

/// Applies the past-epoch policy after a Commit is merged: upgrades a group stored by an earlier version (other join
/// settings are kept), records when the previous epoch became past and drops past epochs past their lifetime.
pub(crate) fn keep_past_epochs(group: &mut MlsGroup, provider: &ProfileProvider) -> Result<()> {
    let policy = openmls::group::PastEpochDeletionPolicy::MaxEpochs(MAX_PAST_EPOCHS);
    if group.past_epoch_deletion_policy() != &policy {
        group
            .set_past_epoch_deletion_policy(provider, policy)
            .map_err(|_| Error::StateUnavailable)?;
    }
    let previous = group
        .epoch()
        .as_u64()
        .checked_sub(1)
        .ok_or(Error::StateUnavailable)?;
    let mut record = load_past_epochs(group, provider)?;
    record.retain(|(epoch, _)| *epoch < previous);
    record.push((previous, unix_now()));
    store_past_epochs(group, provider, &record)?;
    prune_expired_past_epochs(group, provider)
}

/// Keeps the past epochs that became past less than [`PAST_EPOCH_SECRET_LIFETIME`] ago: OpenMLS
/// only knows when an epoch began, so when each epoch became past is recorded here, and OpenMLS is told how many of the
/// newest past epochs to keep. A past epoch without a record (written by an earlier version) is dropped. Called after a
/// merged Commit and before every state-writing group operation. The current epoch is never dropped.
pub(crate) fn prune_expired_past_epochs(
    group: &mut MlsGroup,
    provider: &ProfileProvider,
) -> Result<()> {
    let current = group.epoch().as_u64();
    let now = unix_now();
    let lifetime = PAST_EPOCH_SECRET_LIFETIME.as_secs();
    let record = load_past_epochs(group, provider)?;
    let mut keep = Vec::new();
    for epoch in (current.saturating_sub(MAX_PAST_EPOCHS as u64)..current).rev() {
        match record.iter().find(|(e, _)| *e == epoch) {
            Some(&(e, became_past)) if now < became_past.saturating_add(lifetime) => {
                keep.insert(0, (e, became_past))
            }
            _ => break,
        }
    }
    group
        .delete_past_epoch_secrets(
            provider,
            openmls::group::PastEpochDeletion::before_timestamp(CLOCK_EPOCH)
                .max_past_epochs(keep.len()),
        )
        .map_err(|_| Error::StateUnavailable)?;
    if keep != record {
        store_past_epochs(group, provider, &keep)?;
    }
    Ok(())
}

const PAST_EPOCHS_LABEL: &[u8] = b"SafeTapPastEpochs";

fn past_epochs_key(group: &MlsGroup) -> Vec<u8> {
    [PAST_EPOCHS_LABEL, group.group_id().as_slice()].concat()
}

/// Removes a deleted group's past-epoch record (epoch numbers and times only; the
/// secrets themselves live under the group's labels and go with `MlsGroup::delete`).
/// Every path that deletes a group calls this so no record outlives its group.
pub(crate) fn remove_past_epochs(provider: &ProfileProvider, group_id: &[u8]) -> Result<()> {
    let mut values = provider
        .storage()
        .values
        .write()
        .map_err(|_| Error::StateUnavailable)?;
    values.remove([PAST_EPOCHS_LABEL, group_id].concat().as_slice());
    Ok(())
}

/// `(epoch, became past at, UNIX seconds)`, oldest first, at most [`MAX_PAST_EPOCHS`], epochs strictly increasing.
/// A malformed record fails closed.
fn load_past_epochs(group: &MlsGroup, provider: &ProfileProvider) -> Result<Vec<(u64, u64)>> {
    let values = provider
        .storage()
        .values
        .read()
        .map_err(|_| Error::StateUnavailable)?;
    let Some(bytes) = values.get(past_epochs_key(group).as_slice()) else {
        return Ok(Vec::new());
    };
    if bytes.is_empty() || bytes.len() % 16 != 0 || bytes.len() / 16 > MAX_PAST_EPOCHS {
        return Err(Error::StateUnavailable);
    }
    let record: Vec<(u64, u64)> = bytes
        .as_chunks::<8>()
        .0
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[epoch, became_past]| (u64::from_be_bytes(*epoch), u64::from_be_bytes(*became_past)))
        .collect();
    if record.windows(2).any(|w| matches!(w, [a, b] if a.0 >= b.0)) {
        return Err(Error::StateUnavailable);
    }
    Ok(record)
}

fn store_past_epochs(
    group: &MlsGroup,
    provider: &ProfileProvider,
    record: &[(u64, u64)],
) -> Result<()> {
    // `saturating_sub` keeps the start at most `record.len()`, so `get` never fails here.
    let record = record
        .get(record.len().saturating_sub(MAX_PAST_EPOCHS)..)
        .ok_or(Error::StateUnavailable)?;
    let mut values = provider
        .storage()
        .values
        .write()
        .map_err(|_| Error::StateUnavailable)?;
    let key = past_epochs_key(group);
    if record.is_empty() {
        values.remove(key.as_slice());
    } else {
        let bytes: Vec<u8> = record
            .iter()
            .flat_map(|(e, t)| [e.to_be_bytes(), t.to_be_bytes()].concat())
            .collect();
        values.insert(key, bytes.into());
    }
    Ok(())
}

fn unix_now() -> u64 {
    let now = ClockTime::now();
    #[cfg(test)]
    let now = now + CLOCK_AHEAD.with(std::cell::Cell::get);
    now.duration_since(CLOCK_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
std::thread_local! {
    /// Test-only: how far this thread's clock runs ahead for the past-epoch lifetime.
    pub(crate) static CLOCK_AHEAD: std::cell::Cell<std::time::Duration> = const { std::cell::Cell::new(std::time::Duration::ZERO) };
}

fn export(provider: ProfileProvider) -> Result<SharedSnapshotValues> {
    let mut map = provider
        .storage()
        .values
        .write()
        .map_err(|_| Error::StateUnavailable)?;
    Ok(std::mem::take(&mut *map))
}

fn check_members(group: &MlsGroup, state: &mut Snapshot) -> Result<()> {
    if group.ciphersuite() != SUITE {
        return Err(Error::CryptoRejected);
    }
    let members: Vec<_> = group.members().collect();
    if members.len() != 2
        || members
            .iter()
            .any(|m| m.credential.credential_type() != CredentialType::Basic)
    {
        return Err(Error::UnexpectedMembers);
    }
    let own = members
        .iter()
        .find(|m| m.credential.serialized_content() == state.identity);
    if own.map(|m| m.signature_key.as_slice()) != Some(state.signature_public.as_slice()) {
        return Err(Error::UnexpectedMembers);
    }
    let peer_id = state
        .peer_identity
        .as_deref()
        .ok_or(Error::StateUnavailable)?;
    let peer = members
        .iter()
        .find(|m| m.credential.serialized_content() == peer_id)
        .ok_or(Error::UnexpectedMembers)?;
    if let Some(pinned) = &state.peer_signature {
        if pinned != &peer.signature_key {
            return Err(Error::UnexpectedMembers);
        }
    } else {
        // TOFU for the isolated fixture, not production identity verification.
        state.peer_signature = Some(peer.signature_key.clone());
    }
    Ok(())
}

/// Every SDK operation works on a fresh overlay. Failure leaves `base` untouched.
pub fn evaluate(base: &Snapshot, operation: Operation) -> Result<Prepared> {
    let provider = base.provider()?;
    let stored_signer = read_operation_signer(base, &provider)?;
    evaluate_with_context(base, operation, provider, stored_signer, None)
}

fn read_operation_signer(base: &Snapshot, provider: &ProfileProvider) -> Result<SignatureKeyPair> {
    let stored_signer = SignatureKeyPair::read(
        provider.storage(),
        &base.signature_public,
        SUITE.signature_algorithm(),
    )
    .ok_or(Error::StateUnavailable)?;
    if stored_signer.signature_scheme() != SUITE.signature_algorithm()
        || stored_signer.public() != base.signature_public.as_slice()
    {
        return Err(Error::StateUnavailable);
    }
    Ok(stored_signer)
}

fn evaluate_with_context(
    base: &Snapshot,
    mut operation: Operation,
    provider: ProfileProvider,
    stored_signer: SignatureKeyPair,
    loaded_group: Option<MlsGroup>,
) -> Result<Prepared> {
    // Lazy first preparation; validated keys may move to a Snapshot-local hint.
    // Receive/select perform no derivation and carry only an already valid key.
    let signing = signer_hint::may_sign(&operation);
    let (signer_row, prepared_key) = match base.take_signer_hint(&provider, &stored_signer)? {
        Some(lease) => {
            let (row, key) = lease.into_parts();
            (Some(row), Some(key))
        }
        None => {
            let row = if signing {
                signer_hint::SignerRow::read(base, &stored_signer)
            } else {
                None
            };
            (row, None)
        }
    };
    #[cfg(test)]
    if signing {
        if prepared_key.is_some() {
            signer_hint::SIGNING_HITS.with(|n| n.set(n.get() + 1));
        } else {
            signer_hint::COLD_SIGNERS.with(|n| n.set(n.get() + 1));
        }
    } else if prepared_key.is_some() {
        signer_hint::CARRIES.with(|n| n.set(n.get() + 1));
    }
    let (signer, dormant_key) = if signing {
        let signer = match prepared_key {
            Some(key) => {
                openmls_basic_credential::OperationSigner::with_prepared(&stored_signer, key)
                    .unwrap_or_else(|_| stored_signer.operation_signer())
            }
            None => stored_signer.operation_signer(),
        };
        (signer, None)
    } else {
        // A receive/select/merge never prepares a key. It may carry an already
        // validated key dormant, with full pre/post row/source validation.
        (stored_signer.operation_signer(), prepared_key)
    };
    let credential = CredentialWithKey {
        credential: BasicCredential::new(base.identity.clone()).into(),
        signature_key: base.signature_public.clone().into(),
    };
    let mut next = base.clone();
    next.group_hint = group_hint::empty();
    next.signer_hint = signer_hint::empty();
    let mut completed_group = None;
    let mut wire = None;
    let mut welcome = None;
    let mut plaintext = None;
    let mut attachments = None;
    let mut control = None;
    let mut report = None;
    let mut reported_epoch = None;
    let control_only = matches!(&operation, Operation::ReceiveControl(_));
    match &mut operation {
        Operation::SelectGroup(group_id) => {
            let pin = base
                .known_groups
                .iter()
                .find(|pin| pin.group_id.as_slice() == group_id.as_slice())
                .ok_or(Error::StateUnavailable)?;
            next.group_id = Some(pin.group_id.clone());
            next.peer_identity = Some(pin.peer_identity.clone());
            next.peer_signature = Some(pin.peer_signature.clone());
            let group = next.group(&provider)?;
            if group.pending_commit().is_none() {
                check_members(&group, &mut next)?;
            }
            reported_epoch = Some(group.epoch().as_u64());
        }
        Operation::KeyPackage => {
            let bundle = KeyPackage::builder()
                .leaf_node_capabilities(leaf_capabilities())
                .build(SUITE, &provider, &signer, credential)
                .map_err(|_| Error::CryptoRejected)?;
            wire = Some(
                bundle
                    .key_package()
                    .tls_serialize_detached()
                    .map_err(|_| Error::InvalidInput)?,
            );
        }
        Operation::Open {
            group_id,
            peer_identity,
            key_package,
        } => {
            if CredentialBinding::decode(&base.identity).is_ok() && base.peer_signature.is_none() {
                return Err(Error::UnexpectedMembers);
            }
            if base.group_id.is_some()
                || group_id.is_empty()
                || group_id.len() > 256
                || peer_identity.is_empty()
                || peer_identity.len() > 256
                || peer_identity.as_slice() == base.identity.as_slice()
                || key_package.len() > MAX_WIRE
            {
                return Err(Error::InvalidInput);
            }
            let package = KeyPackageIn::tls_deserialize_exact(&key_package)
                .map_err(|_| Error::InvalidInput)?
                .validate(provider.crypto(), ProtocolVersion::Mls10)
                .map_err(|_| Error::CryptoRejected)?;
            if package.leaf_node().credential().serialized_content() != peer_identity.as_slice() {
                return Err(Error::UnexpectedMembers);
            }
            let config = MlsGroupCreateConfig::builder()
                .ciphersuite(SUITE)
                .capabilities(leaf_capabilities())
                .use_ratchet_tree_extension(true)
                .wire_format_policy(PURE_CIPHERTEXT_WIRE_FORMAT_POLICY)
                .max_past_epochs(MAX_PAST_EPOCHS)
                .build();
            let mut group = MlsGroup::new_with_group_id(
                &provider,
                &signer,
                &config,
                GroupId::from_slice(group_id),
                credential,
            )
            .map_err(|_| Error::CryptoRejected)?;
            let (commit, invitation, _) = group
                .add_members(&provider, &signer, &[package])
                .map_err(|_| Error::CryptoRejected)?;
            wire = Some(
                commit
                    .tls_serialize_detached()
                    .map_err(|_| Error::InvalidInput)?,
            );
            welcome = Some(
                invitation
                    .tls_serialize_detached()
                    .map_err(|_| Error::InvalidInput)?,
            );
            next.group_id = Some(std::mem::take(group_id));
            next.peer_identity = Some(std::mem::take(peer_identity));
            // Pending state is persisted; do not merge before server acceptance.
            reported_epoch = Some(group.epoch().as_u64());
        }
        Operation::Join {
            group_id,
            peer_identity,
            welcome: bytes,
        } => {
            if CredentialBinding::decode(&base.identity).is_ok() && base.peer_signature.is_none() {
                return Err(Error::UnexpectedMembers);
            }
            if base.group_id.is_some()
                || group_id.is_empty()
                || group_id.len() > 256
                || peer_identity.is_empty()
                || peer_identity.len() > 256
                || peer_identity.as_slice() == base.identity.as_slice()
                || bytes.len() > MAX_WIRE
            {
                return Err(Error::InvalidInput);
            }
            let incoming =
                MlsMessageIn::tls_deserialize_exact(&bytes).map_err(|_| Error::InvalidInput)?;
            #[allow(
                clippy::wildcard_enum_match_arm,
                reason = "MlsMessageBodyIn is an openmls enum; only a Welcome is accepted and any variant openmls adds must stay rejected"
            )]
            let invitation = match incoming.extract() {
                MlsMessageBodyIn::Welcome(w) => w,
                _ => return Err(Error::InvalidInput),
            };
            let config = MlsGroupJoinConfig::builder()
                .wire_format_policy(PURE_CIPHERTEXT_WIRE_FORMAT_POLICY)
                .max_past_epochs(MAX_PAST_EPOCHS)
                .build();
            let staged = StagedWelcome::new_from_welcome(&provider, &config, invitation, None)
                .map_err(|_| Error::CryptoRejected)?;
            let group = staged
                .into_group(&provider)
                .map_err(|_| Error::CryptoRejected)?;
            if group.group_id().as_slice() != group_id.as_slice() {
                return Err(Error::UnexpectedMembers);
            }
            next.group_id = Some(std::mem::take(group_id));
            next.peer_identity = Some(std::mem::take(peer_identity));
            check_members(&group, &mut next)?;
            reported_epoch = Some(group.epoch().as_u64());
        }
        op @ (Operation::MergeAcceptedCommit
        | Operation::ClearClosedCommit
        | Operation::Send(_)
        | Operation::Receive(_)
        | Operation::ReceiveControl(_)
        | Operation::SendBound { .. }
        | Operation::SendBoundAttachments { .. }
        | Operation::SendBoundControl { .. }
        | Operation::ReceiveBound { .. }
        | Operation::Update) => {
            let mut group = match loaded_group {
                Some(group) => group,
                None => base.group_for_operation(&provider)?,
            };
            // Every operation here writes the state: enforce the past-epoch lifetime first (a late message of an
            // epoch that became past more than seven days ago is no longer decrypted).
            prune_expired_past_epochs(&mut group, &provider)?;
            match op {
                Operation::MergeAcceptedCommit => {
                    group
                        .merge_pending_commit(&provider)
                        .map_err(|_| Error::CryptoRejected)?;
                    keep_past_epochs(&mut group, &provider)?;
                    check_members(&group, &mut next)?;
                }
                Operation::ClearClosedCommit => {
                    group
                        .clear_pending_commit(provider.storage())
                        .map_err(|_| Error::CryptoRejected)?;
                }
                Operation::Send(body) => {
                    if CredentialBinding::decode(&base.identity).is_ok() {
                        return Err(Error::UnsupportedControl);
                    }
                    if body.len() > MAX_BODY {
                        return Err(Error::InvalidInput);
                    }
                    let message = group
                        .create_message(&provider, &signer, body)
                        .map_err(|_| Error::CryptoRejected)?;
                    wire = Some(
                        message
                            .tls_serialize_detached()
                            .map_err(|_| Error::InvalidInput)?,
                    );
                }
                Operation::SendBound { binding, body } => {
                    let routing = binding::ValidatedRouting::new(binding)?;
                    let aad = check_binding(base, &routing, true, group.epoch().as_u64())?;
                    // Report tag (report_tag.rs): identity signature over the routing and a body commitment.
                    let nonce = provider
                        .rand()
                        .random_vec(report_tag::REPORT_NONCE_SIZE)
                        .map_err(|_| Error::CryptoRejected)?;
                    let signed =
                        report_tag::signed_bytes(binding, &report_tag::commitment(&nonce, body)?)?;
                    #[allow(unused_mut)]
                    // read_operation_signer already checked this snapshot's scheme
                    // and public identity. Reuse its operation-local signer for both
                    // signatures. Each sign still checks the seed and public key.
                    let mut signature = signer.sign(&signed).map_err(|_| Error::CryptoRejected)?;
                    #[cfg(test)]
                    if report_tag::CORRUPT_SIGNATURE.with(|flag| flag.get()) {
                        signature[0] ^= 1;
                    }
                    let tag = binding::ReportTag { nonce, signature };
                    let payload =
                        zeroize::Zeroizing::new(binding::encode_application_tagged_validated(
                            &routing,
                            body,
                            &[],
                            None,
                            Some(tag),
                        )?);
                    group.set_aad(aad);
                    let message = group
                        .create_message(&provider, &signer, &payload)
                        .map_err(|_| Error::CryptoRejected)?;
                    wire = Some(
                        message
                            .tls_serialize_detached()
                            .map_err(|_| Error::InvalidInput)?,
                    );
                }
                Operation::SendBoundAttachments {
                    binding,
                    body,
                    attachments: manifests,
                } => {
                    let routing = binding::ValidatedRouting::new(binding)?;
                    let aad = check_binding(base, &routing, true, group.epoch().as_u64())?;
                    let payload = zeroize::Zeroizing::new(
                        binding::encode_application_content_validated(&routing, body, manifests)?,
                    );
                    group.set_aad(aad);
                    let message = group
                        .create_message(&provider, &signer, &payload)
                        .map_err(|_| Error::CryptoRejected)?;
                    wire = Some(
                        message
                            .tls_serialize_detached()
                            .map_err(|_| Error::InvalidInput)?,
                    );
                }
                Operation::SendBoundControl {
                    binding,
                    body,
                    attachments: manifests,
                    control: private_control,
                } => {
                    let routing = binding::ValidatedRouting::new(binding)?;
                    let aad = check_binding(base, &routing, true, group.epoch().as_u64())?;
                    let payload =
                        zeroize::Zeroizing::new(binding::encode_application_event_validated(
                            &routing,
                            body,
                            manifests,
                            Some(private_control),
                        )?);
                    group.set_aad(aad);
                    let message = group
                        .create_message(&provider, &signer, &payload)
                        .map_err(|_| Error::CryptoRejected)?;
                    wire = Some(
                        message
                            .tls_serialize_detached()
                            .map_err(|_| Error::InvalidInput)?,
                    );
                }
                Operation::ReceiveBound {
                    binding,
                    wire: bytes,
                } => {
                    let routing = binding::ValidatedRouting::new(binding)?;
                    let aad = check_binding(base, &routing, false, group.epoch().as_u64())?;
                    if bytes.is_empty() || bytes.len() > MAX_WIRE {
                        return Err(Error::InvalidInput);
                    }
                    let incoming = MlsMessageIn::tls_deserialize_exact(&bytes)
                        .map_err(|_| Error::InvalidInput)?
                        .try_into_protocol_message()
                        .map_err(|_| Error::InvalidInput)?;
                    let processed = group
                        .process_message(&provider, incoming)
                        .map_err(|_| Error::CryptoRejected)?;
                    if processed.aad() != aad
                        || processed.epoch().as_u64() != binding.mls_epoch
                        || processed.credential().serialized_content() != binding.sender_credential
                    {
                        return Err(Error::CryptoRejected);
                    }
                    let ProcessedMessageContent::ApplicationMessage(body) =
                        processed.into_content()
                    else {
                        return Err(Error::UnsupportedControl);
                    };
                    let payload = zeroize::Zeroizing::new(body.into_bytes());
                    let content =
                        binding::decode_application_content_validated(&payload, &routing)?;
                    if let Some(tag) = &content.report {
                        // The sender's pinned identity key must have signed this routing and body.
                        let key = base
                            .peer_signature
                            .as_deref()
                            .ok_or(Error::CryptoRejected)?;
                        report_tag::verify(
                            key,
                            binding,
                            &tag.nonce,
                            &content.body,
                            &tag.signature,
                        )?;
                    }
                    report = content.report.map(|tag| (tag.nonce, tag.signature));
                    plaintext = Some(content.body);
                    attachments = Some(content.attachments);
                    control = content.control;
                }
                Operation::Receive(bytes) | Operation::ReceiveControl(bytes) => {
                    if bytes.len() > MAX_WIRE {
                        return Err(Error::InvalidInput);
                    }
                    let incoming = MlsMessageIn::tls_deserialize_exact(&bytes)
                        .map_err(|_| Error::InvalidInput)?
                        .try_into_protocol_message()
                        .map_err(|_| Error::InvalidInput)?;
                    let processed = group
                        .process_message(&provider, incoming)
                        .map_err(|_| Error::CryptoRejected)?;
                    if Some(processed.credential().serialized_content())
                        != next.peer_identity.as_deref()
                    {
                        return Err(Error::UnexpectedMembers);
                    }
                    #[allow(
                        clippy::wildcard_enum_match_arm,
                        reason = "ProcessedMessageContent is an openmls enum; proposals and any variant openmls adds must stay rejected"
                    )]
                    match processed.into_content() {
                        ProcessedMessageContent::ApplicationMessage(body) => {
                            if control_only || CredentialBinding::decode(&base.identity).is_ok() {
                                return Err(Error::UnsupportedControl);
                            }
                            plaintext = Some(body.into_bytes())
                        }
                        ProcessedMessageContent::StagedCommitMessage(commit) => {
                            if commit.queued_proposals().next().is_some()
                                || commit.update_path_leaf_node().is_none()
                            {
                                return Err(Error::UnsupportedControl);
                            }
                            group
                                .merge_staged_commit(&provider, *commit)
                                .map_err(|_| Error::CryptoRejected)?;
                            keep_past_epochs(&mut group, &provider)?;
                            check_members(&group, &mut next)?;
                        }
                        _ => return Err(Error::UnsupportedControl),
                    }
                }
                Operation::Update => {
                    let (commit, _, _) = group
                        .self_update(&provider, &signer, LeafNodeParameters::default())
                        .map_err(|_| Error::CryptoRejected)?
                        .into_contents();
                    wire = Some(
                        commit
                            .tls_serialize_detached()
                            .map_err(|_| Error::InvalidInput)?,
                    );
                }
                // Unreachable: the outer match arm admits only the operations listed above.
                Operation::KeyPackage
                | Operation::Open { .. }
                | Operation::Join { .. }
                | Operation::SelectGroup(_) => return Err(Error::InvalidInput),
            }
            reported_epoch = Some(group.epoch().as_u64());
            completed_group = Some(group);
        }
    }
    if wire.as_ref().is_some_and(|bytes| bytes.len() > MAX_WIRE)
        || welcome.as_ref().is_some_and(|bytes| bytes.len() > MAX_WIRE)
    {
        return Err(Error::InvalidInput);
    }
    let epoch = if let Some(epoch) = reported_epoch {
        Some(epoch)
    } else if next.group_id.is_some() {
        // KeyPackage may retain a previously selected group without loading it.
        // From parts, that group's part may not have been passed: no epoch then.
        if base.partial_parts {
            next.group(&provider)
                .ok()
                .map(|group| group.epoch().as_u64())
        } else {
            Some(next.group(&provider)?.epoch().as_u64())
        }
    } else {
        None
    };
    next.kv = export(provider)?;
    next.revision = base.revision.checked_add(1).ok_or(Error::InvalidInput)?;
    next.validate_encoded_size()?;
    if let Some(group) = completed_group {
        next.bind_group_hint(group);
    }
    let prepared_key = if signing {
        signer.into_prepared_key()
    } else {
        drop(signer);
        dormant_key
    };
    if let (Some(row), Some(prepared)) = (signer_row, prepared_key) {
        next.bind_signer_hint(row, &stored_signer, prepared);
    }
    Ok(Prepared {
        expected_revision: base.revision,
        epoch,
        next,
        wire,
        welcome,
        plaintext,
        attachments,
        control,
        report,
    })
}

#[cfg(test)]
mod profile_tests;

#[cfg(test)]
mod pq_suite_tests;

#[cfg(test)]
mod roster_tests;

#[cfg(test)]
mod key_package_tests;
#[cfg(test)]
mod report_tag_tests;
#[cfg(test)]
mod sealed_tests;
#[cfg(test)]
mod sealed_token_tests;

#[cfg(test)]
mod snapshot_performance_tests;

#[cfg(test)]
mod operation_signer_tests;

#[cfg(test)]
mod operation_wipe_tests {
    use super::*;
    #[test]
    fn plaintext_is_wiped_on_drop_and_on_pre_dispatch_failures() {
        OPERATION_WIPE.with(|p| p.set((0, false)));
        for operation in [
            Operation::Send(vec![7; 1024]),
            Operation::SendBound {
                binding: RoutingBinding::default(),
                body: vec![7; 1024],
            },
            Operation::SendBoundAttachments {
                binding: RoutingBinding::default(),
                body: vec![7; 1024],
                attachments: Vec::new(),
            },
            Operation::SendBoundControl {
                binding: RoutingBinding::default(),
                body: vec![7; 1024],
                attachments: Vec::new(),
                control: MessageControl::default(),
            },
        ] {
            drop(operation);
        }
        OPERATION_WIPE.with(|p| assert_eq!(p.get(), (4, true)));
        let base = Snapshot::bootstrap(b"public dummy").unwrap();
        assert!(evaluate_in_group(&base, &[3; 16], Operation::Send(vec![8; 1024])).is_err());
        OPERATION_WIPE.with(|p| assert_eq!(p.get(), (5, true)));
        assert!(evaluate_pinned(&base, Operation::Send(vec![9; 1024]), &[0; 32]).is_err());
        OPERATION_WIPE.with(|p| assert_eq!(p.get(), (6, true)));
    }
}

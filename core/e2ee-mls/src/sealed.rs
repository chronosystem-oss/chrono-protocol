/*
 * chrono-protocol
 * sealed.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/08.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Sender hiding S2: per-device envelope keys and single-shot HPKE envelopes
//! around a whole MLS message, so a server relaying the envelope sees neither the
//! MLS `group_id`/epoch nor the routing AAD with sender and recipient credentials.
//!
//! The HPKE configuration is the MLS suite's (KEM X-Wing / MLKEM768-X25519, which
//! hpke-rs computes as code point 0x647a; HKDF-SHA256; AES-128-GCM). Envelope keys
//! live in the provider storage map under their own label, so both state codecs
//! carry them and states without a key keep their exact bytes.
//!
//! Rotating also draws the mailbox's 32-byte access key, and the
//! identity key signs the mailbox, access key and envelope key together, so a relay
//! cannot hand different peers a different access key or mailbox for the same
//! recipient. The access key is returned for registration and never stored.
use crate::{
    binding::CredentialBinding, export, group_hint, signer_hint, Error, Result, Snapshot, SUITE,
};
use openmls_traits::{
    crypto::OpenMlsCrypto, random::OpenMlsRand, types::HpkeCiphertext, OpenMlsProvider,
};
use serde::Deserialize;
use zeroize::{Zeroize, Zeroizing};

/// Signed by the identity key when an envelope public key is published.
pub const SEALED_KEY_DOMAIN: &[u8] = b"SafeTap Sealed Key v2\0";
/// The mailbox access key (the sealed-delivery MAC key) drawn at each rotation.
pub const SEALED_ACCESS_KEY_SIZE: usize = 32;
/// HPKE `info` prefix; the 16-byte mailbox follows.
pub const ENVELOPE_INFO: &[u8] = b"SafeTap Sealed Envelope v1\0";
/// HPKE KEM code point written into every envelope (IANA / draft-ietf-hpke-pq).
pub const ENVELOPE_KEM: u16 = 0x647a;
/// Whole-envelope bound, equal to the server's sealed-delivery limit.
pub const MAX_ENVELOPE: usize = 256 * 1024;
/// X-Wing public key and encapsulation sizes (ML-KEM-768 + X25519).
pub const SEALED_PUBLIC_KEY_SIZE: usize = 1216;
pub const SEALED_ENC_SIZE: usize = 1120;

const MAGIC: &[u8; 4] = b"STSE";
const VERSION: u8 = 1;
/// magic(4) ‖ version(1) ‖ kem(2) ‖ key version(8)
const HEADER: usize = 15;
const AEAD_TAG: usize = 16;
const KEY_LABEL: &[u8] = b"SafeTapSealedKey";
const MAILBOX_SIZE: usize = 16;

/// The new public key, the mailbox access key and their identity-key signature,
/// for registration.
pub struct SealedKeyPublication {
    pub version: u64,
    pub public_key: Vec<u8>,
    pub access_key: Vec<u8>,
    pub signature: Vec<u8>,
}

impl Drop for SealedKeyPublication {
    fn drop(&mut self) {
        self.access_key.zeroize();
    }
}

impl std::fmt::Debug for SealedKeyPublication {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SealedKeyPublication")
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

/// Input of a rotation: this device's own mailbox, which the signature covers.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SealedKeyRotateRequest {
    pub mailbox_id: Vec<u8>,
}

/// A peer's published envelope key, checked before sealing to it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SealedKeyVerification {
    pub credential: Vec<u8>,
    /// The peer's identity signature key (Ed25519), already pinned by the caller.
    pub public_key: Vec<u8>,
    pub key_version: u64,
    pub mailbox_id: Vec<u8>,
    #[serde(deserialize_with = "crate::binding::secret_bytes::deserialize")]
    pub access_key: Vec<u8>,
    pub sealed_public_key: Vec<u8>,
    pub signature: Vec<u8>,
}

impl Drop for SealedKeyVerification {
    fn drop(&mut self) {
        self.access_key.zeroize();
    }
}

/// Seal a payload to a recipient's verified envelope key.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SealRequest {
    pub sealed_public_key: Vec<u8>,
    pub key_version: u64,
    pub mailbox_id: Vec<u8>,
    #[serde(deserialize_with = "crate::binding::secret_bytes::deserialize")]
    pub payload: Vec<u8>,
}

impl Drop for SealRequest {
    fn drop(&mut self) {
        self.payload.zeroize();
    }
}

/// Open an envelope addressed to this device's mailbox.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenRequest {
    pub mailbox_id: Vec<u8>,
    pub envelope: Vec<u8>,
}

/// Domain-separated bytes the identity key signs for one envelope key:
/// `domain ‖ credential ‖ version BE ‖ mailbox 16 ‖ access key 32 ‖ public key 1216`.
pub fn sealed_key_content(
    credential: &[u8],
    version: u64,
    mailbox_id: &[u8],
    access_key: &[u8],
    public_key: &[u8],
) -> Result<Vec<u8>> {
    CredentialBinding::decode(credential)?;
    let mailbox_id = mailbox(mailbox_id)?;
    if version == 0
        || access_key.len() != SEALED_ACCESS_KEY_SIZE
        || access_key.iter().all(|byte| *byte == 0)
        || public_key.len() != SEALED_PUBLIC_KEY_SIZE
    {
        return Err(Error::InvalidInput);
    }
    let mut out = SEALED_KEY_DOMAIN.to_vec();
    out.extend_from_slice(credential);
    out.extend_from_slice(&version.to_be_bytes());
    out.extend_from_slice(mailbox_id);
    out.extend_from_slice(access_key);
    out.extend_from_slice(public_key);
    Ok(out)
}

/// Checks a peer's envelope key signature (status 3 when it does not verify).
pub fn verify_sealed_key(request: &SealedKeyVerification) -> Result<()> {
    if request.public_key.len() != 32 || request.signature.len() != 64 {
        return Err(Error::InvalidInput);
    }
    let content = Zeroizing::new(sealed_key_content(
        &request.credential,
        request.key_version,
        &request.mailbox_id,
        &request.access_key,
        &request.sealed_public_key,
    )?);
    crate::ProfileProvider::default()
        .crypto()
        .verify_signature(
            SUITE.signature_algorithm(),
            &content,
            &request.public_key,
            &request.signature,
        )
        .map_err(|_| Error::CryptoRejected)
}

fn mailbox(id: &[u8]) -> Result<&[u8]> {
    if id.len() != MAILBOX_SIZE || id.iter().all(|byte| *byte == 0) {
        return Err(Error::InvalidInput);
    }
    Ok(id)
}

fn info(mailbox_id: &[u8]) -> Vec<u8> {
    [ENVELOPE_INFO, mailbox_id].concat()
}

fn header(key_version: u64) -> [u8; HEADER] {
    let mut out = [0; HEADER];
    out[..4].copy_from_slice(MAGIC);
    out[4] = VERSION;
    out[5..7].copy_from_slice(&ENVELOPE_KEM.to_be_bytes());
    out[7..].copy_from_slice(&key_version.to_be_bytes());
    out
}

/// `magic ‖ version ‖ kem ‖ key version ‖ enc ‖ HPKE ciphertext`; the header is
/// the HPKE AAD and the mailbox is bound through `info`. No state is read.
pub fn seal_envelope(request: &SealRequest) -> Result<Vec<u8>> {
    let mailbox_id = mailbox(&request.mailbox_id)?;
    if request.key_version == 0
        || request.sealed_public_key.len() != SEALED_PUBLIC_KEY_SIZE
        || request.payload.is_empty()
        || request.payload.len() > MAX_ENVELOPE - HEADER - SEALED_ENC_SIZE - AEAD_TAG
    {
        return Err(Error::InvalidInput);
    }
    let head = header(request.key_version);
    let sealed = crate::ProfileProvider::default()
        .crypto()
        .hpke_seal(
            SUITE.hpke_config(),
            &request.sealed_public_key,
            &info(mailbox_id),
            &head,
            &request.payload,
        )
        .map_err(|_| Error::CryptoRejected)?;
    let enc = sealed.kem_output.as_slice();
    let ciphertext = sealed.ciphertext.as_slice();
    if enc.len() != SEALED_ENC_SIZE || ciphertext.len() != request.payload.len() + AEAD_TAG {
        return Err(Error::CryptoRejected);
    }
    let mut out = Vec::with_capacity(HEADER + enc.len() + ciphertext.len());
    out.extend_from_slice(&head);
    out.extend_from_slice(enc);
    out.extend_from_slice(ciphertext);
    Ok(out)
}

fn key_name(version: u64) -> Vec<u8> {
    [KEY_LABEL, &version.to_be_bytes()].concat()
}

/// Stored value: u16 private length ‖ private ‖ public.
fn split_key(value: &[u8]) -> Result<(&[u8], &[u8])> {
    let (length, rest) = value
        .split_first_chunk::<2>()
        .ok_or(Error::StateUnavailable)?;
    let length = u16::from_be_bytes(*length) as usize;
    let (private, public) = rest
        .split_at_checked(length)
        .ok_or(Error::StateUnavailable)?;
    if private.is_empty() || public.len() != SEALED_PUBLIC_KEY_SIZE {
        return Err(Error::StateUnavailable);
    }
    Ok((private, public))
}

impl Snapshot {
    /// Versions of the stored envelope keys, ascending. A key of another shape
    /// under the label fails closed.
    pub fn sealed_key_versions(&self) -> Result<Vec<u64>> {
        let mut versions = Vec::new();
        for key in self.kv.keys() {
            let Some(rest) = key.strip_prefix(KEY_LABEL) else {
                continue;
            };
            let suffix: [u8; 8] = rest.try_into().map_err(|_| Error::StateUnavailable)?;
            let version = u64::from_be_bytes(suffix);
            if version == 0 {
                return Err(Error::StateUnavailable);
            }
            versions.push(version);
        }
        versions.sort_unstable();
        Ok(versions)
    }

    /// Creates the next envelope key, keeps it and the previous one (an envelope
    /// sealed just before a rotation still opens), deletes older ones, draws a new
    /// access key for `mailbox_id`, and signs mailbox, access key and public key
    /// with the identity key. Returns the advanced state; the access key is not kept.
    pub fn rotate_sealed_key(&self, mailbox_id: &[u8]) -> Result<(Self, SealedKeyPublication)> {
        let mailbox_id = mailbox(mailbox_id)?;
        let versions = self.sealed_key_versions()?;
        let version = versions
            .last()
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(Error::InvalidInput)?;
        let provider = self.provider()?;
        let ikm = Zeroizing::new(
            provider
                .rand()
                .random_vec(32)
                .map_err(|_| Error::CryptoRejected)?,
        );
        let pair = provider
            .crypto()
            .derive_hpke_keypair(SUITE.hpke_config(), &ikm)
            .map_err(|_| Error::CryptoRejected)?;
        let private: &[u8] = &pair.private;
        if pair.public.len() != SEALED_PUBLIC_KEY_SIZE
            || private.is_empty()
            || private.len() > u16::MAX as usize
        {
            return Err(Error::CryptoRejected);
        }
        let mut value = Zeroizing::new(Vec::with_capacity(2 + private.len() + pair.public.len()));
        value.extend_from_slice(&(private.len() as u16).to_be_bytes());
        value.extend_from_slice(private);
        value.extend_from_slice(&pair.public);
        {
            let mut values = provider
                .storage()
                .values
                .write()
                .map_err(|_| Error::StateUnavailable)?;
            for old in versions.iter().filter(|old| **old + 1 < version) {
                values.remove(&key_name(*old));
            }
            values.insert(key_name(version), value.to_vec().into());
        }
        let access_key = Zeroizing::new(
            provider
                .rand()
                .random_vec(SEALED_ACCESS_KEY_SIZE)
                .map_err(|_| Error::CryptoRejected)?,
        );
        if access_key.len() != SEALED_ACCESS_KEY_SIZE || access_key.iter().all(|byte| *byte == 0) {
            return Err(Error::CryptoRejected);
        }
        let content = Zeroizing::new(sealed_key_content(
            &self.identity,
            version,
            mailbox_id,
            &access_key,
            &pair.public,
        )?);
        let signature = self.sign_validated(&content)?;
        let mut next = self.clone();
        next.group_hint = group_hint::empty();
        next.signer_hint = signer_hint::empty();
        next.kv = export(provider)?;
        next.revision = self
            .revision
            .checked_add(1)
            .ok_or(Error::RevisionConflict)?;
        next.validate_encoded_size()?;
        Ok((
            next,
            SealedKeyPublication {
                version,
                public_key: pair.public,
                access_key: access_key.to_vec(),
                signature,
            },
        ))
    }

    /// Opens an envelope sealed to one of this device's stored keys. The state is
    /// only read. Any malformed, misaddressed or tampered envelope is status 3,
    /// except an unknown key version (status 2: rotate or ask for a resend).
    pub fn open_envelope(&self, request: &OpenRequest) -> Result<Zeroizing<Vec<u8>>> {
        let mailbox_id = mailbox(&request.mailbox_id)?;
        let envelope = &request.envelope;
        if envelope.len() > MAX_ENVELOPE || envelope.len() < HEADER + SEALED_ENC_SIZE + AEAD_TAG + 1
        {
            return Err(Error::InvalidInput);
        }
        // The length was checked above (at least HEADER + SEALED_ENC_SIZE bytes), so these splits cannot fail.
        let (header, body) = envelope
            .split_at_checked(HEADER)
            .ok_or(Error::InvalidInput)?;
        let (magic, rest) = header.split_first_chunk::<4>().ok_or(Error::InvalidInput)?;
        let (format, rest) = rest.split_first().ok_or(Error::InvalidInput)?;
        let (kem, rest) = rest.split_first_chunk::<2>().ok_or(Error::InvalidInput)?;
        let (version, _) = rest.split_first_chunk::<8>().ok_or(Error::InvalidInput)?;
        if magic != MAGIC || *format != VERSION || *kem != ENVELOPE_KEM.to_be_bytes() {
            return Err(Error::CryptoRejected);
        }
        let version = u64::from_be_bytes(*version);
        let (kem_output, ciphertext) = body
            .split_at_checked(SEALED_ENC_SIZE)
            .ok_or(Error::InvalidInput)?;
        let stored = self
            .kv
            .get(&key_name(version))
            .ok_or(Error::StateUnavailable)?;
        let (private, _) = split_key(stored)?;
        let input = HpkeCiphertext {
            kem_output: kem_output.to_vec().into(),
            ciphertext: ciphertext.to_vec().into(),
        };
        let opened = crate::ProfileProvider::default()
            .crypto()
            .hpke_open(
                SUITE.hpke_config(),
                &input,
                private,
                &info(mailbox_id),
                header,
            )
            .map_err(|_| Error::CryptoRejected)?;
        Ok(Zeroizing::new(opened))
    }
}

/// Reads the routing binding an opened envelope's MLS message carries as its AAD,
/// so the receiver can pick the group. The result is an **unauthenticated hint**:
/// `receive_bound` then authenticates the AAD, epoch and sender credential with MLS.
/// Only a PrivateMessage whose AAD is the binding's exact canonical encoding and
/// whose outer `group_id`/epoch match it is accepted.
pub fn wire_routing(wire: &[u8]) -> Result<crate::binding::RoutingBinding> {
    use openmls::prelude::tls_codec::Deserialize as _;
    use openmls::prelude::{MlsMessageIn, ProtocolMessage};
    use prost::Message as _;
    if wire.is_empty() || wire.len() > crate::MAX_WIRE {
        return Err(Error::InvalidInput);
    }
    let message = MlsMessageIn::tls_deserialize_exact(wire)
        .map_err(|_| Error::InvalidInput)?
        .try_into_protocol_message()
        .map_err(|_| Error::CryptoRejected)?;
    let ProtocolMessage::PrivateMessage(private) = message else {
        return Err(Error::CryptoRejected);
    };
    let aad = private.aad();
    let binding = crate::binding::RoutingBinding::decode(aad).map_err(|_| Error::CryptoRejected)?;
    let routing =
        crate::binding::ValidatedRouting::new(&binding).map_err(|_| Error::CryptoRejected)?;
    if routing.canonical() != aad
        || private.group_id().as_slice() != binding.group_id.as_slice()
        || private.epoch().as_u64() != binding.mls_epoch
    {
        return Err(Error::CryptoRejected);
    }
    Ok(binding)
}

/*
 * chrono-protocol
 * activation.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Fixed activation signing domains. This is application framing, not a new
//! primitive. The pinned SDK credential signer performs Ed25519 after binding.
use crate::{binding::CredentialBinding, Error, Result};
use serde::{Deserialize, Serialize};

pub const OWNERSHIP_DOMAIN: &[u8] = b"SafeTap-E2EE-Activation-Ownership-v1\0";
pub const FINALIZE_DOMAIN: &[u8] = b"SafeTap-E2EE-Activation-Finalize-v1\0";
pub const KEY_CONFIRMATION_DOMAIN: &[u8] = b"SafeTap-E2EE-Key-Confirmation-v1\0";
pub const HISTORY_BLOB_GRANT_DOMAIN: &[u8] = b"SafeTap-E2EE-History-Blob-Grant-v1\0";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryBlobGrantRequest {
    pub operation_id: Vec<u8>,
    pub activation_id: Vec<u8>,
    pub old_identity_id: Vec<u8>,
    pub new_identity_id: Vec<u8>,
    pub credential: Vec<u8>,
    pub public_key: Vec<u8>,
    pub watermark: u64,
    pub archive_manifest_digest: Vec<u8>,
}

impl HistoryBlobGrantRequest {
    pub fn signing_content(&self) -> Result<Vec<u8>> {
        for value in [
            &self.operation_id,
            &self.activation_id,
            &self.old_identity_id,
            &self.new_identity_id,
        ] {
            sized(value, 16)?;
        }
        if self.old_identity_id == self.new_identity_id || self.watermark > i64::MAX as u64 {
            return Err(Error::InvalidInput);
        }
        let identity = CredentialBinding::decode(&self.credential)?;
        if identity.identity_epoch < 2 {
            return Err(Error::InvalidInput);
        }
        sized(&self.public_key, 32)?;
        sized(&self.archive_manifest_digest, 32)?;
        let mut bytes = HISTORY_BLOB_GRANT_DOMAIN.to_vec();
        bytes.extend_from_slice(&self.operation_id);
        bytes.extend_from_slice(&self.activation_id);
        bytes.extend_from_slice(&self.old_identity_id);
        bytes.extend_from_slice(&self.new_identity_id);
        bytes.extend_from_slice(&self.watermark.to_be_bytes());
        bytes.extend_from_slice(&self.archive_manifest_digest);
        Ok(bytes)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyChangeRosterIdentity {
    pub account: Vec<u8>,
    pub identity_id: Vec<u8>,
    pub identity_epoch: u64,
    pub credential: Vec<u8>,
    pub public_key: Vec<u8>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyChangeRoster {
    pub environment: u8,
    pub thread_id: Vec<u8>,
    pub old_group_id: Vec<u8>,
    pub old_generation: u64,
    pub identities: [KeyChangeRosterIdentity; 2],
}

impl KeyChangeRoster {
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        if !(1..=3).contains(&self.environment)
            || self.old_generation == 0
            || self.old_generation > i64::MAX as u64
        {
            return Err(Error::InvalidInput);
        }
        sized(&self.thread_id, 16)?;
        sized(&self.old_group_id, 16)?;
        if self.identities[0].account >= self.identities[1].account
            || self.identities[0].identity_id == self.identities[1].identity_id
        {
            return Err(Error::InvalidInput);
        }
        let mut bytes = b"STKEYCH1".to_vec();
        bytes.push(self.environment);
        bytes.extend_from_slice(&self.thread_id);
        bytes.extend_from_slice(&self.old_group_id);
        bytes.extend_from_slice(&self.old_generation.to_be_bytes());
        for identity in &self.identities {
            sized(&identity.account, 16)?;
            sized(&identity.identity_id, 16)?;
            sized(&identity.public_key, 32)?;
            let credential = CredentialBinding::decode(&identity.credential)?;
            if credential.environment != self.environment
                || credential.account.as_slice() != identity.account
                || credential.identity_epoch != identity.identity_epoch
            {
                return Err(Error::InvalidInput);
            }
            bytes.extend_from_slice(&identity.account);
            bytes.extend_from_slice(&identity.identity_id);
            bytes.extend_from_slice(&identity.identity_epoch.to_be_bytes());
            bytes.extend_from_slice(&identity.credential);
            bytes.extend_from_slice(&identity.public_key);
        }
        bytes.extend_from_slice(&1u16.to_be_bytes());
        bytes.extend_from_slice(&1u16.to_be_bytes());
        Ok(bytes)
    }
}

/// An explicit UI confirmation of the current peer roster. The caller supplies
/// the exact locally displayed roster digest, never an arbitrary signing body.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyConfirmationRequest {
    pub operation_id: Vec<u8>,
    pub own_identity_id: Vec<u8>,
    pub credential: Vec<u8>,
    pub public_key: Vec<u8>,
    pub roster_digest: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyConfirmationVerification {
    pub binding: KeyConfirmationRequest,
    pub signature: Vec<u8>,
}

/// Verify the operation/identity-id/roster-digest signature with the supplied
/// key. Success alone does not authenticate `credential`: the host must bind
/// that key to the expected identity and compare its trusted displayed roster.
pub fn verify_key_confirmation(request: &KeyConfirmationVerification) -> Result<()> {
    use openmls_traits::{crypto::OpenMlsCrypto, OpenMlsProvider};
    if request.signature.len() != 64 {
        return Err(Error::InvalidInput);
    }
    let content = request.binding.signing_content()?;
    crate::ProfileProvider::default()
        .crypto()
        .verify_signature(
            crate::SUITE.signature_algorithm(),
            &content,
            &request.binding.public_key,
            &request.signature,
        )
        .map_err(|_| Error::CryptoRejected)
}

impl KeyConfirmationRequest {
    pub fn signing_content(&self) -> Result<Vec<u8>> {
        sized(&self.operation_id, 16)?;
        sized(&self.own_identity_id, 16)?;
        CredentialBinding::decode(&self.credential)?;
        sized(&self.public_key, 32)?;
        sized(&self.roster_digest, 32)?;
        let mut bytes = KEY_CONFIRMATION_DOMAIN.to_vec();
        bytes.extend_from_slice(&self.operation_id);
        bytes.extend_from_slice(&self.own_identity_id);
        bytes.extend_from_slice(&self.roster_digest);
        Ok(bytes)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnershipBinding {
    pub operation_id: Vec<u8>,
    pub old_identity_id: Vec<u8>,
    pub old_identity_epoch: u64,
    pub new_credential: Vec<u8>,
    pub new_public_key: Vec<u8>,
    pub nonce: Vec<u8>,
    pub expires_at: u64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinalizeBinding {
    pub activation_id: Vec<u8>,
    pub challenge_id: Vec<u8>,
    pub old_identity_id: Vec<u8>,
    pub old_identity_epoch: u64,
    pub new_credential: Vec<u8>,
    pub new_public_key: Vec<u8>,
    pub fence_generation: u64,
    pub prepared_digest: Vec<u8>,
    pub watermark_digest: Vec<u8>,
    pub archive_manifest_digest: Option<Vec<u8>>,
    pub loss_range_digest: Option<Vec<u8>>,
    pub nonce: Vec<u8>,
    pub expires_at: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnershipSignRequest {
    pub binding: OwnershipBinding,
    pub challenge: Vec<u8>,
    pub now_milliseconds: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinalizeSignRequest {
    pub binding: FinalizeBinding,
    pub challenge: Vec<u8>,
    pub now_milliseconds: u64,
}

fn sized(bytes: &[u8], count: usize) -> Result<()> {
    if bytes.len() != count || bytes.iter().all(|byte| *byte == 0) {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn identity(old_epoch: u64, credential: &[u8], key: &[u8]) -> Result<()> {
    let binding = CredentialBinding::decode(credential)?;
    if old_epoch == 0 || old_epoch >= i64::MAX as u64 || binding.identity_epoch != old_epoch + 1 {
        return Err(Error::InvalidInput);
    }
    sized(key, 32)
}

fn expires(expiry: u64, now: u64) -> Result<()> {
    if expiry <= now || expiry > i64::MAX as u64 || expiry - now > 300_000 {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

impl OwnershipBinding {
    pub fn signing_content(&self, now: u64) -> Result<Vec<u8>> {
        sized(&self.operation_id, 16)?;
        sized(&self.old_identity_id, 16)?;
        identity(
            self.old_identity_epoch,
            &self.new_credential,
            &self.new_public_key,
        )?;
        sized(&self.nonce, 32)?;
        expires(self.expires_at, now)?;
        let mut bytes = OWNERSHIP_DOMAIN.to_vec();
        bytes.extend_from_slice(&self.operation_id);
        bytes.extend_from_slice(&self.old_identity_id);
        bytes.extend_from_slice(&self.old_identity_epoch.to_be_bytes());
        bytes.extend_from_slice(&self.new_credential);
        bytes.extend_from_slice(&self.new_public_key);
        bytes.extend_from_slice(&self.nonce);
        bytes.extend_from_slice(&self.expires_at.to_be_bytes());
        Ok(bytes)
    }
}

impl FinalizeBinding {
    pub fn signing_content(&self, now: u64) -> Result<Vec<u8>> {
        sized(&self.activation_id, 16)?;
        sized(&self.challenge_id, 16)?;
        sized(&self.old_identity_id, 16)?;
        identity(
            self.old_identity_epoch,
            &self.new_credential,
            &self.new_public_key,
        )?;
        if self.fence_generation == 0 || self.fence_generation > i64::MAX as u64 {
            return Err(Error::InvalidInput);
        }
        sized(&self.prepared_digest, 32)?;
        sized(&self.watermark_digest, 32)?;
        sized(&self.nonce, 32)?;
        expires(self.expires_at, now)?;
        let mut bytes = FINALIZE_DOMAIN.to_vec();
        bytes.extend_from_slice(&self.activation_id);
        bytes.extend_from_slice(&self.challenge_id);
        bytes.extend_from_slice(&self.old_identity_id);
        bytes.extend_from_slice(&self.old_identity_epoch.to_be_bytes());
        bytes.extend_from_slice(&self.new_credential);
        bytes.extend_from_slice(&self.new_public_key);
        bytes.extend_from_slice(&self.fence_generation.to_be_bytes());
        bytes.extend_from_slice(&self.prepared_digest);
        bytes.extend_from_slice(&self.watermark_digest);
        for optional in [&self.archive_manifest_digest, &self.loss_range_digest] {
            match optional {
                Some(digest) => {
                    sized(digest, 32)?;
                    bytes.push(1);
                    bytes.extend_from_slice(digest);
                }
                None => bytes.push(0),
            }
        }
        bytes.extend_from_slice(&self.nonce);
        bytes.extend_from_slice(&self.expires_at.to_be_bytes());
        Ok(bytes)
    }
}

pub(crate) fn validate_ownership(
    request: &OwnershipSignRequest,
    credential: &[u8],
    key: &[u8],
) -> Result<()> {
    if request.binding.new_credential != credential
        || request.binding.new_public_key != key
        || request.challenge != request.binding.signing_content(request.now_milliseconds)?
    {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

pub(crate) fn validate_finalize(
    request: &FinalizeSignRequest,
    credential: &[u8],
    key: &[u8],
) -> Result<()> {
    if request.binding.new_credential != credential
        || request.binding.new_public_key != key
        || request.challenge != request.binding.signing_content(request.now_milliseconds)?
    {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

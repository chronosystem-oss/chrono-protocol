/*
 * chrono-protocol
 * report_tag.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/08.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Report tags for pairwise text messages: the sender's identity key signs the
//! environment, thread, both credentials, the logical id and a hiding commitment
//! to the body, inside the encrypted application envelope. A recipient can later
//! show a relay that this sender sent it something in that thread under that
//! logical id, without revealing the body or the nonce.
use crate::binding::{CredentialBinding, RoutingBinding};
use crate::{Error, Result, SUITE};
use openmls_traits::{crypto::OpenMlsCrypto, types::HashType, OpenMlsProvider};

pub const REPORT_TAG_DOMAIN: &[u8] = b"SafeTap Report Tag v1\0";
pub const REPORT_COMMIT_DOMAIN: &[u8] = b"SafeTap Report Commit v1\0";
pub const REPORT_NONCE_SIZE: usize = 32;
pub const REPORT_SIGNATURE_SIZE: usize = 64;
const CREDENTIAL_SIZE: usize = 49;
const ID_SIZE: usize = 16;

/// SHA-256(domain ‖ nonce ‖ body).
pub fn commitment(nonce: &[u8], body: &[u8]) -> Result<[u8; 32]> {
    if nonce.len() != REPORT_NONCE_SIZE {
        return Err(Error::InvalidInput);
    }
    let digest = crate::ProfileProvider::default()
        .crypto()
        .hash(
            HashType::Sha2_256,
            &[REPORT_COMMIT_DOMAIN, nonce, body].concat(),
        )
        .map_err(|_| Error::CryptoRejected)?;
    digest.try_into().map_err(|_| Error::CryptoRejected)
}

/// domain ‖ environment(1) ‖ thread(16) ‖ sender credential(49) ‖ recipient credential(49) ‖ logical id(16) ‖ commitment(32).
pub fn signed_bytes(binding: &RoutingBinding, commitment: &[u8]) -> Result<Vec<u8>> {
    let environment = u8::try_from(binding.environment).map_err(|_| Error::InvalidInput)?;
    if binding.thread_id.len() != ID_SIZE
        || binding.logical_id.len() != ID_SIZE
        || commitment.len() != 32
        || binding.sender_credential.len() != CREDENTIAL_SIZE
        || binding.recipient_credential.len() != CREDENTIAL_SIZE
        || CredentialBinding::decode(&binding.sender_credential).is_err()
        || CredentialBinding::decode(&binding.recipient_credential).is_err()
    {
        return Err(Error::InvalidInput);
    }
    let mut out = Vec::with_capacity(
        REPORT_TAG_DOMAIN.len() + 1 + ID_SIZE + 2 * CREDENTIAL_SIZE + ID_SIZE + 32,
    );
    out.extend_from_slice(REPORT_TAG_DOMAIN);
    out.push(environment);
    out.extend_from_slice(&binding.thread_id);
    out.extend_from_slice(&binding.sender_credential);
    out.extend_from_slice(&binding.recipient_credential);
    out.extend_from_slice(&binding.logical_id);
    out.extend_from_slice(commitment);
    Ok(out)
}

/// Checks a received tag against the sender's pinned identity signature key.
pub fn verify(
    public_key: &[u8],
    binding: &RoutingBinding,
    nonce: &[u8],
    body: &[u8],
    signature: &[u8],
) -> Result<()> {
    if public_key.len() != 32 || signature.len() != REPORT_SIGNATURE_SIZE {
        return Err(Error::CryptoRejected);
    }
    let content = signed_bytes(binding, &commitment(nonce, body)?)?;
    crate::ProfileProvider::default()
        .crypto()
        .verify_signature(SUITE.signature_algorithm(), &content, public_key, signature)
        .map_err(|_| Error::CryptoRejected)
}

#[cfg(test)]
std::thread_local! {
    /// Test-only: make the next tags on this thread carry a corrupted signature, so a receiver's check can be exercised.
    pub(crate) static CORRUPT_SIGNATURE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

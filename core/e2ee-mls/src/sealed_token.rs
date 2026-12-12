/*
 * chrono-protocol
 * sealed_token.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/08.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Sender hiding S4a: Privacy Pass publicly verifiable tokens (RFC 9578 token type
//! 0x0002, blind RSA 2048, RSABSSA-SHA384-PSS-Deterministic per RFC 9474), so a relay
//! can limit how many sealed envelopes one authenticated user sends without learning
//! which envelope a token pays for.
//!
//! Only public-key operations run here (blind, unblind, verify); the issuer signs
//! elsewhere. Keys are accepted only in the canonical RSASSA-PSS SPKI form (SHA-384,
//! MGF1-SHA384, 48-byte salt), 2048-bit modulus and e = 65537, at most two at once.
//! The pending state holds the blinding inverses and is secret.
use crate::{Error, Result};
use blind_rsa_signatures::{
    BlindMessage, BlindSignature, BlindingResult, DefaultRng, PublicKeySha384PSSDeterministic,
    Secret,
};
use openmls_traits::{
    crypto::OpenMlsCrypto, random::OpenMlsRand, types::HashType, OpenMlsProvider,
};
use serde::Deserialize;
use zeroize::{Zeroize, Zeroizing};

pub const TOKEN_TYPE: u16 = 0x0002;
/// Modulus size in bytes (RFC 9578 `Nk`).
pub const TOKEN_NK: usize = 256;
pub const TOKEN_NONCE_SIZE: usize = 32;
/// token_type(2) ‖ truncated_token_key_id(1) ‖ blinded_msg(Nk)
pub const TOKEN_REQUEST_SIZE: usize = 2 + 1 + TOKEN_NK;
/// token_type(2) ‖ nonce(32) ‖ challenge_digest(32) ‖ token_key_id(32) ‖ authenticator(Nk)
pub const TOKEN_SIZE: usize = 2 + TOKEN_NONCE_SIZE + 32 + 32 + TOKEN_NK;
pub const MAX_TOKENS_PER_REQUEST: usize = 20;
/// More active issuer keys than this could partition users (key consistency, RFC 9578 §7).
pub const MAX_ISSUER_KEYS: usize = 2;
const MODULUS_BITS: usize = 2048;
const MAX_SPKI: usize = 800;
const PENDING_MAGIC: &[u8; 4] = b"STTP";
const PENDING_VERSION: u8 = 1;

type IssuerKey = PublicKeySha384PSSDeterministic;

/// FFI `sealed_token_request` body: the issuer's active keys (SPKI, current first).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenRequestPlan {
    pub keys: Vec<Vec<u8>>,
    pub issuer_name: String,
    pub count: usize,
}

/// FFI `sealed_token_finalize` body: the pending secret and the issuer's blind
/// signatures concatenated in request order.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenFinalizePlan {
    #[serde(deserialize_with = "crate::binding::secret_bytes::deserialize")]
    pub pending: Vec<u8>,
    pub responses: Vec<u8>,
}

impl Drop for TokenFinalizePlan {
    fn drop(&mut self) {
        self.pending.zeroize();
    }
}

/// Issuance requests ready to send, and the secret needed to finish them.
pub struct TokenIssuance {
    pub requests: Vec<u8>,
    pub pending: TokenPending,
}

/// Secret per-request state (nonces and blinding inverses). No Debug; zeroized on drop.
pub struct TokenPending(Vec<u8>);

impl TokenPending {
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for TokenPending {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

fn sha256(parts: &[&[u8]]) -> Result<[u8; 32]> {
    let digest = crate::ProfileProvider::default()
        .crypto()
        .hash(HashType::Sha2_256, &parts.concat())
        .map_err(|_| Error::CryptoRejected)?;
    digest.try_into().map_err(|_| Error::CryptoRejected)
}

/// Parses one issuer key and refuses anything but the canonical 0x0002 form.
fn issuer_key(spki: &[u8]) -> Result<IssuerKey> {
    validated_key(spki, Some(MODULUS_BITS))
}

fn validated_key(spki: &[u8], bits: Option<usize>) -> Result<IssuerKey> {
    if spki.is_empty() || spki.len() > MAX_SPKI {
        return Err(Error::InvalidInput);
    }
    let key = IssuerKey::from_spki(spki).map_err(|_| Error::InvalidInput)?;
    // from_spki skips the RSASSA-PSS parameters; re-encoding pins hash, MGF and salt length.
    if key.to_spki().map_err(|_| Error::InvalidInput)? != spki {
        return Err(Error::InvalidInput);
    }
    let components = key.components();
    let n = components.n();
    let e = components.e();
    let (leading, first) = n
        .iter()
        .enumerate()
        .find(|(_, b)| **b != 0)
        .ok_or(Error::InvalidInput)?;
    let n_bits = (n.len() - leading) * 8 - first.leading_zeros() as usize;
    if bits.is_some_and(|b| b != n_bits) {
        return Err(Error::InvalidInput);
    }
    let e_start = e.iter().position(|b| *b != 0).ok_or(Error::InvalidInput)?;
    // `e_start` came from `position` on `e`, so `get` always succeeds.
    if e.get(e_start..).ok_or(Error::InvalidInput)? != [0x01, 0x00, 0x01] {
        return Err(Error::InvalidInput);
    }
    Ok(key)
}

/// `TokenChallenge` with empty redemption context and origin info (RFC 9577 §2.1.1).
pub fn challenge_digest(issuer_name: &[u8]) -> Result<[u8; 32]> {
    if issuer_name.is_empty()
        || issuer_name.len() > 255
        || !issuer_name.iter().all(|b| b.is_ascii_graphic())
    {
        return Err(Error::InvalidInput);
    }
    let mut challenge = Vec::with_capacity(2 + 2 + issuer_name.len() + 1 + 2);
    challenge.extend_from_slice(&TOKEN_TYPE.to_be_bytes());
    challenge.extend_from_slice(&(issuer_name.len() as u16).to_be_bytes());
    challenge.extend_from_slice(issuer_name);
    challenge.push(0);
    challenge.extend_from_slice(&0u16.to_be_bytes());
    sha256(&[&challenge])
}

fn token_input(nonce: &[u8], challenge_digest: &[u8], key_id: &[u8]) -> Vec<u8> {
    let mut input = Vec::with_capacity(2 + 32 + 32 + 32);
    input.extend_from_slice(&TOKEN_TYPE.to_be_bytes());
    input.extend_from_slice(nonce);
    input.extend_from_slice(challenge_digest);
    input.extend_from_slice(key_id);
    input
}

/// Blinds `count` new tokens for the first of the issuer's active keys.
pub fn token_request(keys: &[Vec<u8>], issuer_name: &[u8], count: usize) -> Result<TokenIssuance> {
    if keys.is_empty()
        || keys.len() > MAX_ISSUER_KEYS
        || count == 0
        || count > MAX_TOKENS_PER_REQUEST
    {
        return Err(Error::InvalidInput);
    }
    for spki in keys {
        issuer_key(spki)?;
    }
    // `keys` is non-empty (checked above), so `first` always succeeds.
    let spki = keys.first().ok_or(Error::InvalidInput)?;
    let key = issuer_key(spki)?;
    let key_id = sha256(&[spki])?;
    let digest = challenge_digest(issuer_name)?;
    let mut requests = Vec::with_capacity(count * TOKEN_REQUEST_SIZE);
    let mut pending = Zeroizing::new(Vec::with_capacity(
        4 + 1 + 2 + spki.len() + 32 + 1 + count * (TOKEN_NONCE_SIZE + TOKEN_NK),
    ));
    pending.extend_from_slice(PENDING_MAGIC);
    pending.push(PENDING_VERSION);
    pending.extend_from_slice(&(spki.len() as u16).to_be_bytes());
    pending.extend_from_slice(spki);
    pending.extend_from_slice(&digest);
    pending.push(count as u8);
    let mut rng = DefaultRng;
    for _ in 0..count {
        let nonce: [u8; TOKEN_NONCE_SIZE] = crate::ProfileProvider::default()
            .rand()
            .random_array()
            .map_err(|_| Error::CryptoRejected)?;
        let input = token_input(&nonce, &digest, &key_id);
        let mut blinded = key
            .blind(&mut rng, &input)
            .map_err(|_| Error::CryptoRejected)?;
        if blinded.blind_message.len() != TOKEN_NK || blinded.secret.len() != TOKEN_NK {
            blinded.secret.0.zeroize();
            return Err(Error::CryptoRejected);
        }
        requests.extend_from_slice(&TOKEN_TYPE.to_be_bytes());
        requests.push(key_id[31]);
        requests.extend_from_slice(&blinded.blind_message);
        pending.extend_from_slice(&nonce);
        pending.extend_from_slice(&blinded.secret);
        blinded.secret.0.zeroize();
    }
    Ok(TokenIssuance {
        requests,
        pending: TokenPending(std::mem::take(&mut *pending)),
    })
}

/// Unblinds the issuer's responses into tokens; every token's signature is checked.
pub fn token_finalize(pending: &TokenPending, responses: &[u8]) -> Result<Vec<u8>> {
    let bytes = pending.as_bytes();
    let rest = bytes
        .strip_prefix(PENDING_MAGIC.as_slice())
        .ok_or(Error::InvalidInput)?;
    let (&version, rest) = rest.split_first().ok_or(Error::InvalidInput)?;
    if version != PENDING_VERSION {
        return Err(Error::InvalidInput);
    }
    let (spki_len, rest) = rest.split_first_chunk::<2>().ok_or(Error::InvalidInput)?;
    let spki_len = u16::from_be_bytes(*spki_len) as usize;
    if rest.len() < spki_len + 32 + 1 {
        return Err(Error::InvalidInput);
    }
    let (spki, rest) = rest.split_at(spki_len);
    let (digest, rest) = rest.split_at(32);
    let (&count, items) = rest.split_first().ok_or(Error::InvalidInput)?;
    let count = count as usize;
    if count == 0
        || count > MAX_TOKENS_PER_REQUEST
        || items.len() != count * (TOKEN_NONCE_SIZE + TOKEN_NK)
    {
        return Err(Error::InvalidInput);
    }
    if responses.len() != count * TOKEN_NK {
        return Err(Error::InvalidInput);
    }
    let key = issuer_key(spki)?;
    let key_id = sha256(&[spki])?;
    let mut tokens = Vec::with_capacity(count * TOKEN_SIZE);
    for (item, response) in items
        .as_chunks::<{ TOKEN_NONCE_SIZE + TOKEN_NK }>()
        .0
        .iter()
        .zip(responses.as_chunks::<TOKEN_NK>().0.iter())
    {
        let (nonce, inverse) = item.split_at(TOKEN_NONCE_SIZE);
        let input = token_input(nonce, digest, &key_id);
        let authenticator = unblind(&key, response, inverse, &input)?;
        tokens.extend_from_slice(&input);
        tokens.extend_from_slice(&authenticator);
    }
    Ok(tokens)
}

/// Unblinds one blind signature and verifies it (blind_rsa_signatures::finalize checks).
fn unblind(key: &IssuerKey, blind_sig: &[u8], inverse: &[u8], input: &[u8]) -> Result<Vec<u8>> {
    let mut result = BlindingResult {
        blind_message: BlindMessage(Vec::new()),
        secret: Secret(inverse.to_vec()),
        msg_randomizer: None,
    };
    let signature = key.finalize(&BlindSignature(blind_sig.to_vec()), &result, input);
    result.secret.0.zeroize();
    Ok(signature.map_err(|_| Error::CryptoRejected)?.0)
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    /// Unblind-and-verify with any modulus size, for the RFC 9474 A.3 (4096-bit) vector.
    pub fn unblind_any(
        spki: &[u8],
        blind_sig: &[u8],
        inverse: &[u8],
        message: &[u8],
    ) -> Result<Vec<u8>> {
        let key = validated_key(spki, None)?;
        unblind(&key, blind_sig, inverse, message)
    }
}

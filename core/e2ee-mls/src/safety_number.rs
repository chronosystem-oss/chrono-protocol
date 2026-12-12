/*
 * chrono-protocol
 * safety_number.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/06.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Safety numbers for comparing two people's identity keys out of band.
//! Follows the published iterated SHA-512 fingerprint procedure (WhatsApp
//! security whitepaper, "Verifying Keys"): per person
//! `h = SHA-512(0x0000 || keys || id || keys)`, then `h = SHA-512(h || keys)`
//! for 5200 hashes in total; the first 30 bytes give 30 digits (6 chunks of
//! 5 bytes, big-endian, mod 100000). Both 30-digit halves are joined in sorted
//! order. QR payload: version || own fingerprint[..32] || peer fingerprint[..32].
use crate::{Error, Result};
use openmls_traits::{crypto::OpenMlsCrypto, types::HashType};
use serde::Deserialize;

pub const ITERATIONS: usize = 5200;
pub const QR_VERSION: u8 = 1;
pub const QR_LEN: usize = 65;
const FINGERPRINT_VERSION: [u8; 2] = [0, 0];
const ID_LEN: usize = 16;
const KEY_LEN: usize = 32;
const MAX_KEYS: usize = 16;

/// One person: account id (16 bytes) and the Ed25519 public keys of their active devices.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Party {
    pub id: Vec<u8>,
    pub keys: Vec<Vec<u8>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SafetyNumberInput {
    pub version: u32,
    pub local: Party,
    pub peer: Party,
    #[serde(default)]
    pub scanned: Option<Vec<u8>>,
}

pub struct SafetyNumber {
    /// 60 ASCII digits.
    pub digits: Vec<u8>,
    /// QR payload shown by this device.
    pub qr: [u8; QR_LEN],
}

fn fingerprint(crypto: &impl OpenMlsCrypto, party: &Party) -> Result<Vec<u8>> {
    if party.id.len() != ID_LEN || party.id.iter().all(|b| *b == 0) {
        return Err(Error::InvalidInput);
    }
    if party.keys.is_empty()
        || party.keys.len() > MAX_KEYS
        || party.keys.iter().any(|k| k.len() != KEY_LEN)
    {
        return Err(Error::InvalidInput);
    }
    let mut keys: Vec<&Vec<u8>> = party.keys.iter().collect();
    keys.sort();
    if keys.windows(2).any(|pair| matches!(pair, [a, b] if a == b)) {
        return Err(Error::InvalidInput);
    }
    let joined: Vec<u8> = keys.into_iter().flatten().copied().collect();
    let mut input = Vec::with_capacity(2 + joined.len() * 2 + ID_LEN);
    input.extend_from_slice(&FINGERPRINT_VERSION);
    input.extend_from_slice(&joined);
    input.extend_from_slice(&party.id);
    for _ in 0..ITERATIONS {
        input.extend_from_slice(&joined);
        input = crypto
            .hash(HashType::Sha2_512, &input)
            .map_err(|_| Error::CryptoRejected)?;
    }
    Ok(input)
}

fn digits(fingerprint: &[u8]) -> Result<Vec<u8>> {
    // The fingerprint is a SHA-512 output (64 bytes), so the first 30 bytes always exist; a hash that
    // returned fewer is a crypto fault, reported as the error `compute` already uses for a failed hash.
    let head = fingerprint
        .first_chunk::<30>()
        .ok_or(Error::CryptoRejected)?;
    let mut out = Vec::with_capacity(30);
    for chunk in head.as_chunks::<5>().0 {
        let value = chunk.iter().fold(0u64, |acc, b| (acc << 8) | u64::from(*b)) % 100_000;
        out.extend_from_slice(format!("{value:05}").as_bytes());
    }
    Ok(out)
}

fn equal_constant_time(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn compute(crypto: &impl OpenMlsCrypto, input: &SafetyNumberInput) -> Result<SafetyNumber> {
    if input.version != 1 || input.local.id == input.peer.id {
        return Err(Error::InvalidInput);
    }
    let local = fingerprint(crypto, &input.local)?;
    let peer = fingerprint(crypto, &input.peer)?;
    let (local_digits, peer_digits) = (digits(&local)?, digits(&peer)?);
    let digits = if local_digits <= peer_digits {
        [local_digits, peer_digits].concat()
    } else {
        [peer_digits, local_digits].concat()
    };
    let mut qr = [0u8; QR_LEN];
    qr[0] = QR_VERSION;
    // Same reasoning as in `digits`: a SHA-512 output always has 32 bytes.
    let local_head = local.first_chunk::<32>().ok_or(Error::CryptoRejected)?;
    let peer_head = peer.first_chunk::<32>().ok_or(Error::CryptoRejected)?;
    qr[1..33].copy_from_slice(local_head);
    qr[33..65].copy_from_slice(peer_head);
    Ok(SafetyNumber { digits, qr })
}

/// [compute] with RustCrypto (the FFI entry). Not the MLS ProfileCrypto: that one
/// deliberately allows only the suite's SHA-256, and must stay that way for MLS.
pub fn compute_default(input: &SafetyNumberInput) -> Result<SafetyNumber> {
    compute(&openmls_rust_crypto::RustCrypto::default(), input)
}

/// Whether a QR scanned from the peer's screen matches (crossed: their own is our peer).
/// A wrong length or version is invalid input, not a mismatch.
pub fn verify_scanned(computed: &SafetyNumber, scanned: &[u8]) -> Result<bool> {
    let Some((&version, rest)) = scanned.split_first() else {
        return Err(Error::InvalidInput);
    };
    if scanned.len() != QR_LEN || version != QR_VERSION {
        return Err(Error::InvalidInput);
    }
    // The length is exactly QR_LEN (1 + 32 + 32), so both splits succeed.
    let Some((theirs_own, rest)) = rest.split_first_chunk::<32>() else {
        return Err(Error::InvalidInput);
    };
    let Some((theirs_peer, _)) = rest.split_first_chunk::<32>() else {
        return Err(Error::InvalidInput);
    };
    let ok_peer = equal_constant_time(theirs_own, &computed.qr[33..65]);
    let ok_local = equal_constant_time(theirs_peer, &computed.qr[1..33]);
    Ok(ok_peer & ok_local)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openmls_rust_crypto::RustCrypto;

    fn party(id: u8, key: u8) -> Party {
        Party {
            id: vec![id; 16],
            keys: vec![vec![key; 32]],
        }
    }

    fn input(local: Party, peer: Party) -> SafetyNumberInput {
        SafetyNumberInput {
            version: 1,
            local,
            peer,
            scanned: None,
        }
    }

    #[test]
    fn both_sides_see_the_same_sixty_digits_and_crossed_qr_matches() {
        let crypto = RustCrypto::default();
        let a = compute(&crypto, &input(party(1, 0xa1), party(2, 0xb2))).unwrap();
        let b = compute(&crypto, &input(party(2, 0xb2), party(1, 0xa1))).unwrap();
        assert_eq!(a.digits.len(), 60);
        assert!(a.digits.iter().all(u8::is_ascii_digit));
        assert_eq!(a.digits, b.digits);
        assert!(verify_scanned(&a, &b.qr).unwrap());
        assert!(verify_scanned(&b, &a.qr).unwrap());
        // Scanning one's own QR is not a match.
        assert!(!verify_scanned(&a, &a.qr).unwrap());
    }

    #[test]
    fn changed_key_or_account_changes_the_number_and_breaks_the_qr() {
        let crypto = RustCrypto::default();
        let base = compute(&crypto, &input(party(1, 0xa1), party(2, 0xb2))).unwrap();
        let new_key = compute(&crypto, &input(party(1, 0xa1), party(2, 0xb3))).unwrap();
        let moved_key = compute(&crypto, &input(party(1, 0xa1), party(3, 0xb2))).unwrap();
        assert_ne!(base.digits, new_key.digits);
        assert_ne!(base.digits, moved_key.digits);
        let peer_new = compute(&crypto, &input(party(2, 0xb3), party(1, 0xa1))).unwrap();
        assert!(!verify_scanned(&base, &peer_new.qr).unwrap());
    }

    #[test]
    fn key_order_does_not_matter_but_duplicates_and_bad_lengths_are_rejected() {
        let crypto = RustCrypto::default();
        let two = |a: u8, b: u8| Party {
            id: vec![1; 16],
            keys: vec![vec![a; 32], vec![b; 32]],
        };
        let x = compute(&crypto, &input(two(5, 6), party(2, 0xb2))).unwrap();
        let y = compute(&crypto, &input(two(6, 5), party(2, 0xb2))).unwrap();
        assert_eq!(x.digits, y.digits);
        assert!(compute(&crypto, &input(two(5, 5), party(2, 0xb2))).is_err());
        let short = Party {
            id: vec![1; 16],
            keys: vec![vec![1; 31]],
        };
        assert!(compute(&crypto, &input(short, party(2, 0xb2))).is_err());
        let zero_id = Party {
            id: vec![0; 16],
            keys: vec![vec![1; 32]],
        };
        assert!(compute(&crypto, &input(zero_id, party(2, 0xb2))).is_err());
        assert!(compute(&crypto, &input(party(1, 1), party(1, 2))).is_err());
        let mut v2 = input(party(1, 1), party(2, 2));
        v2.version = 2;
        assert!(compute(&crypto, &v2).is_err());
    }

    #[test]
    fn scanned_payload_with_wrong_version_or_length_is_invalid_not_a_mismatch() {
        let crypto = RustCrypto::default();
        let a = compute(&crypto, &input(party(1, 0xa1), party(2, 0xb2))).unwrap();
        let mut wrong = a.qr;
        wrong[0] = 2;
        assert!(verify_scanned(&a, &wrong).is_err());
        assert!(verify_scanned(&a, &a.qr[..64]).is_err());
    }

    /// Fixed vector, computed independently with Python hashlib (not by this code), so iOS,
    /// Android and later builds agree on the procedure.
    #[test]
    fn fixed_vector() {
        let crypto = RustCrypto::default();
        let a = compute(&crypto, &input(party(1, 0xa1), party(2, 0xb2))).unwrap();
        let text = String::from_utf8(a.digits.clone()).unwrap();
        assert_eq!(text, FIXED_DIGITS, "fixed vector changed: {text}");
    }

    const FIXED_DIGITS: &str = "573646030463908150629827967561920193319764906707646436525132";
}

// Created by Kimiharu Miyakoshi on 2026/10/25.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: MIT
//! Differential checks against the previous uncached Dalek call sequence.
//! All keys are throwaway deterministic dummy keys; assertions never print them.
use super::*;
use crate::RustCrypto;
use ed25519_dalek::Signer;
use openmls_traits::crypto::OpenMlsCrypto;
use std::sync::Arc;

// Test-only baseline. No product switch or environment-dependent crypto path.
fn verify_uncached(data: &[u8], public: &[u8], signature: &[u8]) -> Result<(), CryptoError> {
    verify_parsed(parse(public)?, data, signature)
}
fn verify_cached(
    cache: &Mutex<Cache>,
    data: &[u8],
    public: &[u8],
    signature: &[u8],
) -> Result<(), CryptoError> {
    let key = parsed_key_with(cache, public)?;
    #[cfg(target_arch = "aarch64")]
    if !cache.is_poisoned() && !parse(public)?.is_weak() {
        assert!(key.preparation_enabled(), "aarch64 prepared path must be exercised");
    }
    verify_prepared(key, data, signature)
}
fn verify_parsed(key: VerifyingKey, data: &[u8], signature: &[u8]) -> Result<(), CryptoError> {
    if signature.len() != ed25519_dalek::SIGNATURE_LENGTH {
        return Err(CryptoError::CryptoLibraryError);
    }
    let mut bytes = [0; ed25519_dalek::SIGNATURE_LENGTH];
    bytes.copy_from_slice(signature);
    key.verify_strict(data, &ed25519_dalek::Signature::from(bytes))
        .map_err(|_| CryptoError::InvalidSignature)
}
fn verify_prepared(
    key: Arc<PreparedVerifyingKey>,
    data: &[u8],
    signature: &[u8],
) -> Result<(), CryptoError> {
    if signature.len() != ed25519_dalek::SIGNATURE_LENGTH {
        return Err(CryptoError::CryptoLibraryError);
    }
    let mut bytes = [0; ed25519_dalek::SIGNATURE_LENGTH];
    bytes.copy_from_slice(signature);
    key.verify_strict(data, &ed25519_dalek::Signature::from(bytes))
        .map_err(|_| CryptoError::InvalidSignature)
}
fn dummy_key(index: usize) -> ed25519_dalek::SigningKey {
    let mut seed = [42; 32];
    seed[..8].copy_from_slice(&(index as u64).to_be_bytes());
    ed25519_dalek::SigningKey::from_bytes(&seed)
}
fn assert_same(cache: &Mutex<Cache>, data: &[u8], public: &[u8], signature: &[u8]) {
    let expected = verify_uncached(data, public, signature);
    assert!(verify_cached(cache, data, public, signature) == expected);
    // Exercise both first lookup and existing cache hit.
    assert!(verify_cached(cache, data, public, signature) == expected);
    assert!(
        RustCrypto::default().verify_signature(SignatureScheme::ED25519, data, public, signature)
            == expected
    );
}

#[test]
fn cached_and_original_verifiers_agree_on_valid_and_changed_messages_signatures_and_keys() {
    let cache = Mutex::new(Cache::default());
    let signer = dummy_key(1);
    let other = dummy_key(2);
    let public = signer.verifying_key().to_bytes();
    let data = b"public-cache-fixture";
    let signature = signer.sign(data).to_bytes();
    assert!(verify_uncached(data, &public, &signature).is_ok());
    assert_same(&cache, data, &public, &signature);
    assert_same(&cache, b"changed", &public, &signature);
    let mut altered = signature;
    altered[9] ^= 1;
    assert_same(&cache, data, &public, &altered);
    assert_same(&cache, data, &other.verifying_key().to_bytes(), &signature);
    for length in [0, 1, 31, 33, 63, 65] {
        assert_same(&cache, data, &vec![0; length], &signature);
    }
    for length in [0, 1, 63, 65, 128] {
        assert_same(&cache, data, &public, &vec![0; length]);
    }
}

#[test]
fn noncanonical_scalar_small_order_and_noncanonical_point_decisions_remain_strict() {
    let cache = Mutex::new(Cache::default());
    let signer = dummy_key(3);
    let public = signer.verifying_key().to_bytes();
    let data = b"strict-fixture";
    let signature = signer.sign(data).to_bytes();
    let mut invalid_scalar = signature;
    invalid_scalar[32..].fill(0xff);
    assert!(verify_uncached(data, &public, &invalid_scalar) == Err(CryptoError::InvalidSignature));
    assert_same(&cache, data, &public, &invalid_scalar);
    let mut invalid_r = signature;
    invalid_r[..32].fill(0xff);
    assert_same(&cache, data, &public, &invalid_r);
    let mut identity = [0; 32];
    identity[0] = 1;
    // A parseable weak point is cacheable PUBLIC data, but never a valid
    // signature authorization. verify_strict must still reject every time.
    assert!(parse(&identity).is_ok());
    assert!(verify_uncached(data, &identity, &signature) == Err(CryptoError::InvalidSignature));
    for point in [identity, [0; 32], [0xff; 32]] {
        assert_same(&cache, data, &point, &signature);
    }
    let mut weak_r = signature;
    weak_r[..32].copy_from_slice(&identity);
    assert!(verify_uncached(data, &public, &weak_r) == Err(CryptoError::InvalidSignature));
    assert_same(&cache, data, &public, &weak_r);
}

#[test]
fn successful_parse_only_fifo_capacity_and_eviction_are_bounded() {
    let cache = Mutex::new(Cache::default());
    for invalid_length in [0, 31, 33, 64] {
        assert!(parsed_key_with(&cache, &vec![0; invalid_length]).is_err());
    }
    // Find a deterministically non-decompressible 32-byte point using only the
    // upstream parser; unsuccessful parses must not populate the cache.
    let invalid_point = (0..=255)
        .map(|value| [value; 32])
        .find(|point| parse(point).is_err())
        .unwrap();
    assert!(parsed_key_with(&cache, &invalid_point).is_err());
    assert!(cache.lock().unwrap().keys.is_empty());
    let first = dummy_key(10).verifying_key().to_bytes();
    parsed_key_with(&cache, &first).unwrap();
    for index in 11..10 + CAPACITY {
        parsed_key_with(&cache, &dummy_key(index).verifying_key().to_bytes()).unwrap();
    }
    {
        let guard = cache.lock().unwrap();
        assert!(guard.keys.len() == CAPACITY && guard.fifo.len() == CAPACITY);
    }
    // FIFO hits do not change insertion order.
    parsed_key_with(&cache, &first).unwrap();
    parsed_key_with(&cache, &dummy_key(10 + CAPACITY).verifying_key().to_bytes()).unwrap();
    {
        let guard = cache.lock().unwrap();
        assert!(guard.keys.len() == CAPACITY && guard.fifo.len() == CAPACITY);
        assert!(!guard.keys.contains_key(&CacheKey::new(&first).unwrap()));
    }
    parsed_key_with(&cache, &first).unwrap();
    {
        let guard = cache.lock().unwrap();
        assert!(guard.keys.len() == CAPACITY && guard.fifo.len() == CAPACITY);
    }
}

#[test]
fn parallel_hits_and_insertions_do_not_duplicate_fifo_or_hold_verification_lock() {
    let cache = Arc::new(Mutex::new(Cache::default()));
    let first = dummy_key(9000);
    let public = first.verifying_key().to_bytes();
    let parsed = parsed_key_with(&cache, &public).unwrap();
    let guard = cache.try_lock().expect("parsed key must not retain a lock");
    drop(guard);
    assert!(verify_prepared(
        parsed,
        b"lock-free verify",
        &first.sign(b"lock-free verify").to_bytes()
    )
    .is_ok());
    let threads: Vec<_> = (0..8)
        .map(|worker| {
            let cache = Arc::clone(&cache);
            std::thread::spawn(move || {
                for index in 0..80 {
                    let signer = dummy_key(worker * 80 + index);
                    let public = signer.verifying_key().to_bytes();
                    let signature = signer.sign(b"parallel").to_bytes();
                    let parsed = parsed_key_with(&cache, &public).unwrap();
                    assert!(verify_prepared(parsed, b"parallel", &signature).is_ok());
                    parsed_key_with(&cache, &public).unwrap();
                }
            })
        })
        .collect();
    for thread in threads {
        assert!(thread.join().is_ok());
    }
    let guard = cache.lock().unwrap();
    assert!(guard.keys.len() <= CAPACITY && guard.keys.len() == guard.fifo.len());
    assert!(
        guard
            .fifo
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            == guard.fifo.len()
    );
}

#[test]
fn poisoned_cache_falls_back_to_exact_original_parser_and_strict_verification() {
    let cache = Arc::new(Mutex::new(Cache::default()));
    let child = Arc::clone(&cache);
    let poison = std::thread::spawn(move || {
        let _guard = child.lock().unwrap();
        panic!("dummy cache poisoning");
    });
    assert!(poison.join().is_err());
    assert!(cache.is_poisoned());
    let fallback = parsed_key_with(&cache, &dummy_key(4).verifying_key().to_bytes()).unwrap();
    assert!(!fallback.preparation_enabled());
    let signer = dummy_key(4);
    let public = signer.verifying_key().to_bytes();
    let signature = signer.sign(b"fallback").to_bytes();
    assert_same(&cache, b"fallback", &public, &signature);
    assert_same(&cache, b"changed", &public, &signature);
    assert_same(&cache, b"fallback", &[0; 31], &signature);
}

/// Diagnostic baseline only: both branches run the identical strict verifier.
/// Run explicitly in isolation; no product environment switch is introduced.
#[test]
#[ignore = "Explicit release-mode timing diagnostic; not a correctness gate"]
fn compare_cached_and_uncached_parse_with_same_strict_verifier() {
    use std::time::Instant;
    let cache = Mutex::new(Cache::default());
    let signer = dummy_key(10000);
    let public = signer.verifying_key().to_bytes();
    let data = [0x61; 256];
    let signature = signer.sign(&data).to_bytes();
    parsed_key_with(&cache, &public).unwrap();
    for repetition in 0..4 {
        let order = if repetition % 2 == 0 {
            [false, true]
        } else {
            [true, false]
        };
        for cached in order {
            let start = Instant::now();
            for _ in 0..1000 {
                let result = if cached {
                    verify_cached(
                        &cache,
                        std::hint::black_box(&data),
                        std::hint::black_box(&public),
                        std::hint::black_box(&signature),
                    )
                } else {
                    verify_uncached(
                        std::hint::black_box(&data),
                        std::hint::black_box(&public),
                        std::hint::black_box(&signature),
                    )
                };
                assert!(std::hint::black_box(result).is_ok());
            }
            println!("public_verifier_cache_timing cached={cached} repetition={repetition} iterations=1000 payload_bytes=256 elapsed_ns={}", start.elapsed().as_nanos());
        }
    }
}

#[test]
fn cached_public_values_are_shared_by_arc_and_unprepared_poison_fallback_is_original_strict() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<PreparedVerifyingKey>();
    let cache = Mutex::new(Cache::default());
    let signer = dummy_key(11000);
    let public = signer.verifying_key().to_bytes();
    let first = parsed_key_with(&cache, &public).unwrap();
    let second = parsed_key_with(&cache, &public).unwrap();
    assert!(Arc::ptr_eq(&first, &second));
    assert!(Arc::strong_count(&first) >= 3);
    let signature = signer
        .sign(b"same public table, new verification")
        .to_bytes();
    assert_same(
        &cache,
        b"same public table, new verification",
        &public,
        &signature,
    );
    assert_same(&cache, b"different payload", &public, &signature);
    let fallback = PreparedVerifyingKey::unprepared(parse(&public).unwrap());
    assert!(!fallback.preparation_enabled());
    assert!(fallback
        .verify_strict(
            b"same public table, new verification",
            &ed25519_dalek::Signature::from(signature)
        )
        .is_ok());
    assert!(fallback
        .verify_strict(b"changed", &ed25519_dalek::Signature::from(signature))
        .is_err());
}

#[test]
fn byte_budget_evicts_by_actual_type_cost_and_duplicate_arc_is_not_double_charged() {
    let first = dummy_key(12000).verifying_key().to_bytes();
    let second = dummy_key(12001).verifying_key().to_bytes();
    let cost = PreparedVerifyingKey::new(parse(&first).unwrap()).retained_bytes();
    let cache = Mutex::new(Cache {
        byte_limit: cost + cost / 2,
        ..Cache::default()
    });
    let first_arc = parsed_key_with(&cache, &first).unwrap();
    assert_eq!(
        cache.lock().unwrap().retained_bytes,
        first_arc.retained_bytes()
    );
    let repeated = parsed_key_with(&cache, &first).unwrap();
    assert!(Arc::ptr_eq(&first_arc, &repeated));
    assert_eq!(cache.lock().unwrap().retained_bytes, cost);
    let second_arc = parsed_key_with(&cache, &second).unwrap();
    let guard = cache.lock().unwrap();
    assert_eq!(guard.keys.len(), 1);
    assert_eq!(guard.fifo.len(), 1);
    assert!(!guard.keys.contains_key(&CacheKey::new(&first).unwrap()));
    assert_eq!(guard.retained_bytes, second_arc.retained_bytes());
    assert!(guard.retained_bytes <= guard.byte_limit);
    drop(guard);
    // The evicted PUBLIC Arc can still be in flight: this is a cache-owned
    // budget, deliberately not a process-wide hard RSS/lease cap.
    let signer = dummy_key(12000);
    let sig = signer.sign(b"evicted live lease");
    assert!(first_arc.verify_strict(b"evicted live lease", &sig).is_ok());
}
#[test]
fn production_capacity_and_byte_limits_hold_and_weak_keys_skip_heavy_preparation() {
    let cache = Mutex::new(Cache::default());
    for index in 0..CAPACITY + 12 {
        parsed_key_with(&cache, &dummy_key(13000 + index).verifying_key().to_bytes()).unwrap();
    }
    let guard = cache.lock().unwrap();
    assert!(guard.keys.len() <= CAPACITY);
    assert!(guard.retained_bytes <= BYTE_BUDGET);
    assert_eq!(
        guard.retained_bytes,
        guard
            .keys
            .values()
            .map(|v| v.retained_bytes())
            .sum::<usize>()
    );
    drop(guard);
    let mut weak = [0; 32];
    weak[0] = 1;
    let parsed = parsed_key_with(&cache, &weak).unwrap();
    assert!(!parsed.preparation_enabled());
    assert_eq!(
        parsed.retained_bytes(),
        core::mem::size_of::<PreparedVerifyingKey>()
    );
    let signature = dummy_key(14000).sign(b"weak stays rejected").to_bytes();
    assert_same(&cache, b"weak stays rejected", &weak, &signature);
    let tiny = Mutex::new(Cache {
        byte_limit: 1,
        ..Cache::default()
    });
    let uncached = parsed_key_with(&tiny, &dummy_key(14001).verifying_key().to_bytes()).unwrap();
    assert!(uncached.retained_bytes() > 1);
    assert!(tiny.lock().unwrap().keys.is_empty());
    assert_eq!(tiny.lock().unwrap().retained_bytes, 0);
}

#[test]
fn cold_miss_verifies_before_the_cached_hit_and_preserves_arc_identity() {
    let cache=Mutex::new(Cache::default());
    let signer=dummy_key(15000);
    let public=signer.verifying_key().to_bytes();
    let signature=signer.sign(b"public cold miss").to_bytes();
    assert!(cache.lock().unwrap().keys.is_empty());
    assert!(verify_cached(&cache,b"public cold miss",&public,&signature).is_ok());
    assert_eq!(cache.lock().unwrap().keys.len(),1);
    let first=parsed_key_with(&cache,&public).unwrap();
    assert!(verify_cached(&cache,b"public cold miss",&public,&signature).is_ok());
    let second=parsed_key_with(&cache,&public).unwrap();
    assert!(Arc::ptr_eq(&first,&second));
}

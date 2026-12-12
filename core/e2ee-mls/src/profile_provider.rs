/*
 * chrono-protocol
 * profile_provider.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Profile boundary only: all allowed primitives delegate unchanged to upstream.
//! No draft Cargo features are exposed by the SafeTap workspace.
use openmls::prelude::tls_codec::SecretVLBytes;
use openmls_memory_storage::MemoryStorage;
use openmls_rust_crypto::RustCrypto;
use openmls_traits::{crypto::OpenMlsCrypto, types::*, OpenMlsProvider};

#[derive(Default)]
pub(crate) struct ProfileProvider {
    storage: MemoryStorage,
    crypto: ProfileCrypto,
}
impl OpenMlsProvider for ProfileProvider {
    type CryptoProvider = ProfileCrypto;
    type RandProvider = RustCrypto;
    type StorageProvider = MemoryStorage;
    fn crypto(&self) -> &ProfileCrypto {
        &self.crypto
    }
    fn rand(&self) -> &RustCrypto {
        &self.crypto.inner
    }
    fn storage(&self) -> &MemoryStorage {
        &self.storage
    }
}

#[derive(Default)]
pub(crate) struct ProfileCrypto {
    inner: RustCrypto,
    #[cfg(test)]
    forwarded: std::sync::atomic::AtomicUsize,
}
impl ProfileCrypto {
    fn check_hpke(config: &HpkeConfig) -> Result<(), CryptoError> {
        // MLKEM768-X25519 (draft-ietf-hpke-pq, HPKE KEM 0x647a); the upstream enum
        // name is XWingKemDraft6 and the vendored provider maps it to hpke-rs 0x647a.
        if config.0 == HpkeKemType::XWingKemDraft6
            && config.1 == HpkeKdfType::HkdfSha256
            && config.2 == HpkeAeadType::AesGcm128
        {
            Ok(())
        } else {
            Err(CryptoError::UnsupportedCiphersuite)
        }
    }
    fn forwarding(&self) {
        #[cfg(test)]
        self.forwarded
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}
impl OpenMlsCrypto for ProfileCrypto {
    fn supports(&self, ciphersuite: Ciphersuite) -> Result<(), CryptoError> {
        if ciphersuite == super::SUITE {
            Ok(())
        } else {
            Err(CryptoError::UnsupportedCiphersuite)
        }
    }
    fn supported_ciphersuites(&self) -> Vec<Ciphersuite> {
        vec![super::SUITE]
    }
    fn hkdf_extract(
        &self,
        hash_type: HashType,
        salt: &[u8],
        ikm: &[u8],
    ) -> Result<SecretVLBytes, CryptoError> {
        if hash_type != HashType::Sha2_256 {
            return Err(CryptoError::UnsupportedHashAlgorithm);
        }
        self.forwarding();
        self.inner.hkdf_extract(hash_type, salt, ikm)
    }
    fn hmac(
        &self,
        hash_type: HashType,
        key: &[u8],
        message: &[u8],
    ) -> Result<SecretVLBytes, CryptoError> {
        if hash_type != HashType::Sha2_256 {
            return Err(CryptoError::UnsupportedHashAlgorithm);
        }
        self.forwarding();
        self.inner.hmac(hash_type, key, message)
    }
    fn hkdf_expand(
        &self,
        hash_type: HashType,
        prk: &[u8],
        info: &[u8],
        okm_len: usize,
    ) -> Result<SecretVLBytes, CryptoError> {
        if hash_type != HashType::Sha2_256 {
            return Err(CryptoError::UnsupportedHashAlgorithm);
        }
        self.forwarding();
        self.inner.hkdf_expand(hash_type, prk, info, okm_len)
    }
    fn hash(&self, hash_type: HashType, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if hash_type != HashType::Sha2_256 {
            return Err(CryptoError::UnsupportedHashAlgorithm);
        }
        self.forwarding();
        self.inner.hash(hash_type, data)
    }
    fn aead_encrypt(
        &self,
        alg: AeadType,
        key: &[u8],
        data: &[u8],
        nonce: &[u8],
        aad: &[u8],
    ) -> Result<Vec<u8>, CryptoError> {
        if alg != AeadType::Aes128Gcm {
            return Err(CryptoError::UnsupportedAeadAlgorithm);
        }
        self.forwarding();
        self.inner.aead_encrypt(alg, key, data, nonce, aad)
    }
    fn aead_decrypt(
        &self,
        alg: AeadType,
        key: &[u8],
        ct_tag: &[u8],
        nonce: &[u8],
        aad: &[u8],
    ) -> Result<Vec<u8>, CryptoError> {
        if alg != AeadType::Aes128Gcm {
            return Err(CryptoError::UnsupportedAeadAlgorithm);
        }
        self.forwarding();
        self.inner.aead_decrypt(alg, key, ct_tag, nonce, aad)
    }
    fn signature_key_gen(&self, alg: SignatureScheme) -> Result<(Vec<u8>, Vec<u8>), CryptoError> {
        if alg != SignatureScheme::ED25519 {
            return Err(CryptoError::UnsupportedSignatureScheme);
        }
        self.forwarding();
        self.inner.signature_key_gen(alg)
    }
    fn verify_signature(
        &self,
        alg: SignatureScheme,
        data: &[u8],
        pk: &[u8],
        signature: &[u8],
    ) -> Result<(), CryptoError> {
        if alg != SignatureScheme::ED25519 {
            return Err(CryptoError::UnsupportedSignatureScheme);
        }
        self.forwarding();
        self.inner.verify_signature(alg, data, pk, signature)
    }
    fn sign(&self, alg: SignatureScheme, data: &[u8], key: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if alg != SignatureScheme::ED25519 {
            return Err(CryptoError::UnsupportedSignatureScheme);
        }
        self.forwarding();
        self.inner.sign(alg, data, key)
    }
    fn hpke_seal(
        &self,
        config: HpkeConfig,
        pk_r: &[u8],
        info: &[u8],
        aad: &[u8],
        ptxt: &[u8],
    ) -> Result<HpkeCiphertext, CryptoError> {
        Self::check_hpke(&config)?;
        self.forwarding();
        self.inner.hpke_seal(config, pk_r, info, aad, ptxt)
    }
    fn hpke_open(
        &self,
        config: HpkeConfig,
        input: &HpkeCiphertext,
        sk_r: &[u8],
        info: &[u8],
        aad: &[u8],
    ) -> Result<Vec<u8>, CryptoError> {
        Self::check_hpke(&config)?;
        self.forwarding();
        self.inner.hpke_open(config, input, sk_r, info, aad)
    }
    fn hpke_setup_sender_and_export(
        &self,
        config: HpkeConfig,
        pk_r: &[u8],
        info: &[u8],
        exporter_context: &[u8],
        exporter_length: usize,
    ) -> Result<(KemOutput, ExporterSecret), CryptoError> {
        Self::check_hpke(&config)?;
        self.forwarding();
        self.inner.hpke_setup_sender_and_export(
            config,
            pk_r,
            info,
            exporter_context,
            exporter_length,
        )
    }
    fn hpke_setup_receiver_and_export(
        &self,
        config: HpkeConfig,
        enc: &[u8],
        sk_r: &[u8],
        info: &[u8],
        exporter_context: &[u8],
        exporter_length: usize,
    ) -> Result<ExporterSecret, CryptoError> {
        Self::check_hpke(&config)?;
        self.forwarding();
        self.inner.hpke_setup_receiver_and_export(
            config,
            enc,
            sk_r,
            info,
            exporter_context,
            exporter_length,
        )
    }
    fn derive_hpke_keypair(
        &self,
        config: HpkeConfig,
        ikm: &[u8],
    ) -> Result<HpkeKeyPair, CryptoError> {
        Self::check_hpke(&config)?;
        self.forwarding();
        self.inner.derive_hpke_keypair(config, ikm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_crypto_and_random_share_one_upstream_instance() {
        let provider = ProfileProvider::default();
        assert!(std::ptr::eq(provider.rand(), &provider.crypto().inner));
        // Distinct provider lifetimes own distinct RNG and storage objects.
        let other = ProfileProvider::default();
        assert!(!std::ptr::eq(provider.rand(), other.rand()));
        assert!(!std::ptr::eq(provider.storage(), other.storage()));
    }

    #[test]
    fn fresh_providers_generate_independent_random_streams() {
        use openmls_traits::random::OpenMlsRand;
        let first = ProfileProvider::default();
        let second = ProfileProvider::default();
        let a = zeroize::Zeroizing::new(first.rand().random_array::<32>().unwrap());
        let b = zeroize::Zeroizing::new(second.rand().random_array::<32>().unwrap());
        let c = zeroize::Zeroizing::new(first.rand().random_array::<32>().unwrap());
        assert!(
            a.as_slice() != b.as_slice() && a.as_slice() != c.as_slice(),
            "RNG stream repeated"
        );
    }

    use std::sync::atomic::Ordering;

    #[test]
    fn forbidden_signature_suite_hash_and_aead_never_reach_primitives() {
        let crypto = ProfileCrypto::default();
        for value in 1..=256u16 {
            if let Ok(suite) = Ciphersuite::try_from(value) {
                assert_eq!(crypto.supports(suite).is_ok(), suite == crate::SUITE);
            }
        }
        assert_eq!(crypto.supported_ciphersuites(), vec![crate::SUITE]);
        for alg in [
            SignatureScheme::ECDSA_SECP256R1_SHA256,
            SignatureScheme::ECDSA_SECP384R1_SHA384,
            SignatureScheme::ECDSA_SECP521R1_SHA512,
            SignatureScheme::ED448,
        ] {
            assert_eq!(
                crypto.signature_key_gen(alg),
                Err(CryptoError::UnsupportedSignatureScheme)
            );
            assert_eq!(
                crypto.sign(alg, &[], &[]),
                Err(CryptoError::UnsupportedSignatureScheme)
            );
            assert_eq!(
                crypto.verify_signature(alg, &[], &[], &[]),
                Err(CryptoError::UnsupportedSignatureScheme)
            );
        }
        for hash in [HashType::Sha2_384, HashType::Sha2_512] {
            assert_eq!(
                crypto.hash(hash, &[]),
                Err(CryptoError::UnsupportedHashAlgorithm)
            );
            assert!(crypto.hkdf_extract(hash, &[], &[]).is_err());
            assert!(crypto.hkdf_expand(hash, &[], &[], 32).is_err());
            assert!(crypto.hmac(hash, &[], &[]).is_err());
        }
        for alg in [AeadType::Aes256Gcm, AeadType::ChaCha20Poly1305] {
            assert_eq!(
                crypto.aead_encrypt(alg, &[], &[], &[], &[]),
                Err(CryptoError::UnsupportedAeadAlgorithm)
            );
            assert_eq!(
                crypto.aead_decrypt(alg, &[], &[], &[], &[]),
                Err(CryptoError::UnsupportedAeadAlgorithm)
            );
        }
        assert_eq!(crypto.forwarded.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn every_hpke_entry_rejects_foreign_kem_kdf_aead_before_dispatch() {
        let crypto = ProfileCrypto::default();
        let configs = [
            (
                HpkeKemType::DhKemP256,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::AesGcm128,
            ),
            (
                HpkeKemType::DhKemP384,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::AesGcm128,
            ),
            (
                HpkeKemType::DhKemP521,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::AesGcm128,
            ),
            (
                HpkeKemType::DhKem448,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::AesGcm128,
            ),
            (
                HpkeKemType::DhKem25519,
                HpkeKdfType::HkdfSha384,
                HpkeAeadType::AesGcm128,
            ),
            (
                HpkeKemType::DhKem25519,
                HpkeKdfType::HkdfSha512,
                HpkeAeadType::AesGcm128,
            ),
            (
                HpkeKemType::DhKem25519,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::AesGcm256,
            ),
            (
                HpkeKemType::DhKem25519,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::ChaCha20Poly1305,
            ),
            (
                HpkeKemType::DhKem25519,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::Export,
            ),
            // The previous classical suite 0x0001 is no longer accepted.
            (
                HpkeKemType::DhKem25519,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::AesGcm128,
            ),
            (
                HpkeKemType::XWingKemDraft6,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::ChaCha20Poly1305,
            ),
            (
                HpkeKemType::XWingKemDraft6,
                HpkeKdfType::HkdfSha384,
                HpkeAeadType::AesGcm128,
            ),
            (
                HpkeKemType::MlKem768,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::AesGcm128,
            ),
        ];
        for (kem, kdf, aead) in configs {
            let config = || HpkeConfig(kem, kdf, aead);
            let input = HpkeCiphertext {
                kem_output: vec![].into(),
                ciphertext: vec![].into(),
            };
            assert!(matches!(
                crypto.hpke_seal(config(), &[], &[], &[], &[]),
                Err(CryptoError::UnsupportedCiphersuite)
            ));
            assert_eq!(
                crypto.hpke_open(config(), &input, &[], &[], &[]),
                Err(CryptoError::UnsupportedCiphersuite)
            );
            assert!(matches!(
                crypto.hpke_setup_sender_and_export(config(), &[], &[], &[], 32),
                Err(CryptoError::UnsupportedCiphersuite)
            ));
            assert!(matches!(
                crypto.hpke_setup_receiver_and_export(config(), &[], &[], &[], &[], 32),
                Err(CryptoError::UnsupportedCiphersuite)
            ));
            assert!(matches!(
                crypto.derive_hpke_keypair(config(), &[]),
                Err(CryptoError::UnsupportedCiphersuite)
            ));
        }
        assert_eq!(crypto.forwarded.load(Ordering::Relaxed), 0);
    }

    fn hex(value: &serde_json::Value) -> Vec<u8> {
        let text = value.as_str().unwrap();
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn published_rfc9180_x25519_aes128_vector_still_matches_the_upstream_provider() {
        // Public IRTF vector, not generated by this implementation. See evidence provenance.
        // The classical KEM is no longer allowed by the profile; the vector keeps the
        // shared HPKE key schedule of the unchanged upstream provider pinned.
        let vector: serde_json::Value =
            serde_json::from_str(include_str!("../tests/vectors/rfc9180-x25519-aes128.json"))
                .unwrap();
        let config = || {
            HpkeConfig(
                HpkeKemType::DhKem25519,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::AesGcm128,
            )
        };
        let crypto = RustCrypto::default();
        let keys = crypto
            .derive_hpke_keypair(config(), &hex(&vector["ikmR"]))
            .unwrap();
        assert_eq!(&*keys.private, hex(&vector["skRm"]));
        assert_eq!(keys.public.as_slice(), hex(&vector["pkRm"]));
        let first = &vector["encryptions"][0];
        let input = HpkeCiphertext {
            kem_output: hex(&vector["enc"]).into(),
            ciphertext: hex(&first["ct"]).into(),
        };
        let plaintext = crypto
            .hpke_open(
                config(),
                &input,
                &hex(&vector["skRm"]),
                &hex(&vector["info"]),
                &hex(&first["aad"]),
            )
            .unwrap();
        assert_eq!(plaintext, hex(&first["pt"]));
    }

    /// draft-ietf-hpke-pq-05 Appendix A.5 (MLKEM768-X25519, HKDF-SHA256, ChaCha20Poly1305),
    /// extracted mechanically from the published draft text, not generated here. It pins the
    /// hybrid KEM (0x647a), the labeled DeriveKeyPair and the combiner used by suite 0x0010.
    #[test]
    fn published_hpke_pq_mlkem768_x25519_vector_decrypts_and_derives_exact_keys() {
        let vector: serde_json::Value = serde_json::from_str(include_str!(
            "../tests/vectors/hpke-pq-05-mlkem768-x25519-a5.json"
        ))
        .unwrap();
        assert_eq!(vector["kem_id"], 0x647a);
        let crypto = RustCrypto::default();
        let chacha = || {
            HpkeConfig(
                HpkeKemType::XWingKemDraft6,
                HpkeKdfType::HkdfSha256,
                HpkeAeadType::ChaCha20Poly1305,
            )
        };
        let keys = crypto
            .derive_hpke_keypair(chacha(), &hex(&vector["ikmR"]))
            .unwrap();
        assert_eq!(&*keys.private, hex(&vector["skRm"]));
        assert_eq!(keys.public.as_slice(), hex(&vector["pkRm"]));
        let first = &vector["encryptions"][0];
        let input = HpkeCiphertext {
            kem_output: hex(&vector["enc"]).into(),
            ciphertext: hex(&first["ct"]).into(),
        };
        let plaintext = crypto
            .hpke_open(
                chacha(),
                &input,
                &hex(&vector["skRm"]),
                &hex(&vector["info"]),
                &hex(&first["aad"]),
            )
            .unwrap();
        assert_eq!(plaintext, hex(&first["pt"]));
        // A flipped ciphertext bit fails.
        let mut tampered = hex(&first["ct"]);
        tampered[0] ^= 1;
        let bad = HpkeCiphertext {
            kem_output: hex(&vector["enc"]).into(),
            ciphertext: tampered.into(),
        };
        assert!(crypto
            .hpke_open(
                chacha(),
                &bad,
                &hex(&vector["skRm"]),
                &hex(&vector["info"]),
                &hex(&first["aad"])
            )
            .is_err());

        // The profile allows only the suite's AEAD, and derives the same KEM keys
        // (DeriveKeyPair depends on the KEM only).
        let profile = ProfileCrypto::default();
        assert!(matches!(
            profile.derive_hpke_keypair(chacha(), &hex(&vector["ikmR"])),
            Err(CryptoError::UnsupportedCiphersuite)
        ));
        let suite = HpkeConfig(
            HpkeKemType::XWingKemDraft6,
            HpkeKdfType::HkdfSha256,
            HpkeAeadType::AesGcm128,
        );
        let expected = crate::SUITE.hpke_config();
        assert!(expected.0 == suite.0 && expected.1 == suite.1 && expected.2 == suite.2);
        let profile_keys = profile
            .derive_hpke_keypair(suite, &hex(&vector["ikmR"]))
            .unwrap();
        assert_eq!(&*profile_keys.private, hex(&vector["skRm"]));
        assert_eq!(profile_keys.public.as_slice(), hex(&vector["pkRm"]));
    }

    #[test]
    fn suite_is_the_draft_07_hybrid_code_point() {
        assert_eq!(u16::from(crate::SUITE), 0x0010);
        assert_eq!(
            Ciphersuite::try_from(0x0010u16).unwrap(),
            Ciphersuite::MLS_128_MLKEM768X25519_AES128GCM_SHA256_Ed25519
        );
        assert!(
            Ciphersuite::try_from(0x004Fu16).is_err(),
            "provisional upstream code point must not decode"
        );
    }
}

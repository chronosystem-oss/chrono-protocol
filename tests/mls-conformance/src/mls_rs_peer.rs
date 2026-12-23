/*
 * chrono-protocol
 * mls_rs_peer.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/23.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! mls-rs 0.58.2, an MLS implementation that shares no protocol code with OpenMLS.
//!
//! mls-rs has no built-in provider for suite 0x0010, so this file supplies one: MLS, HPKE,
//! key schedule, AES-GCM, SHA-256 and Ed25519 come from mls-rs and its RustCrypto
//! provider; only the ML-KEM-768 + X25519 KEM (HPKE 0x647a) comes from libcrux.
use crate::{Peer, Pin, GROUP};
use hpke_rs_crypto::{types::KemAlgorithm, HpkeCrypto, HpkeDefaultPrng};
use hpke_rs_libcrux::HpkeLibcrux;
use mls_rs::{
    client_builder::{BaseConfig, WithCryptoProvider, WithIdentityProvider},
    crypto::{
        HpkeCiphertext, HpkePsk, HpkePublicKey, HpkeSecretKey, SignaturePublicKey,
        SignatureSecretKey,
    },
    group::ReceivedMessage,
    identity::{
        basic::{BasicCredential, BasicIdentityProvider},
        Credential, SigningIdentity,
    },
    mls_rules::{CommitOptions, DefaultMlsRules, EncryptionOptions},
    CipherSuite, CipherSuiteProvider, Client, CryptoProvider, Group, MlsMessage,
};
use mls_rs_core::error::IntoAnyError;
use mls_rs_crypto_rustcrypto::{aead::Aead, kdf::Kdf, RustCryptoCipherSuite};
use mls_rs_crypto_traits::{KemResult, KemType};
use zeroize::Zeroizing;

const SUITE: CipherSuite = CipherSuite::new(crate::SUITE);
/// Same KDF, AEAD, hash and signature algorithms as 0x0010; only the KEM differs.
const SYMMETRIC: CipherSuite = CipherSuite::CURVE25519_AES128;
const KEM: KemAlgorithm = KemAlgorithm::XWingDraft06;

#[derive(Debug)]
pub struct KemError(String);

impl std::fmt::Display for KemError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for KemError {}
impl IntoAnyError for KemError {
    fn into_dyn_error(self) -> Result<Box<dyn std::error::Error + Send + Sync>, Self> {
        Ok(self.into())
    }
}

fn kem_error(error: impl std::fmt::Debug) -> KemError {
    KemError(format!("{error:?}"))
}

fn hpke() -> hpke_rs::Hpke<HpkeLibcrux> {
    hpke_rs::Hpke::new(
        hpke_rs::Mode::Base,
        KEM,
        hpke_rs_crypto::types::KdfAlgorithm::HkdfSha256,
        hpke_rs_crypto::types::AeadAlgorithm::Aes128Gcm,
    )
}

/// ML-KEM-768 + X25519 (draft-ietf-hpke-pq, 0x647a).
#[derive(Clone)]
pub struct HybridKem;

impl KemType for HybridKem {
    type Error = KemError;

    fn kem_id(&self) -> u16 {
        0x647a
    }
    fn generate_deterministic(
        &self,
        seed: &[u8],
    ) -> Result<(HpkeSecretKey, HpkePublicKey), KemError> {
        let pair = hpke().derive_key_pair(seed).map_err(kem_error)?;
        let (secret, public) = pair.into_keys();
        Ok((
            secret.as_slice().to_vec().into(),
            public.as_slice().to_vec().into(),
        ))
    }
    fn generate(&self) -> Result<(HpkeSecretKey, HpkePublicKey), KemError> {
        let pair = hpke().generate_key_pair().map_err(kem_error)?;
        let (secret, public) = pair.into_keys();
        Ok((
            secret.as_slice().to_vec().into(),
            public.as_slice().to_vec().into(),
        ))
    }
    fn public_key_validate(&self, key: &HpkePublicKey) -> Result<(), KemError> {
        (key.len() == 1216)
            .then_some(())
            .ok_or_else(|| kem_error("public key length"))
    }
    fn encap(&self, remote_key: &HpkePublicKey) -> Result<KemResult, KemError> {
        let mut random = <HpkeLibcrux>::try_prng().map_err(kem_error)?;
        let (shared_secret, enc) =
            <HpkeLibcrux>::kem_encaps(KEM, remote_key, &mut random).map_err(kem_error)?;
        Ok(KemResult { shared_secret, enc })
    }
    fn decap(
        &self,
        enc: &[u8],
        secret_key: &HpkeSecretKey,
        _: &HpkePublicKey,
    ) -> Result<Vec<u8>, KemError> {
        <HpkeLibcrux>::kem_decaps(KEM, enc, secret_key).map_err(kem_error)
    }
    fn seed_length_for_derive(&self) -> usize {
        32
    }
    fn derive_key_pair_uses_dkp_prk(&self) -> bool {
        false
    }
}

type Inner = RustCryptoCipherSuite<HybridKem, Kdf, Aead>;
type InnerError = <Inner as CipherSuiteProvider>::Error;

/// `Inner` reporting the code point 0x0010.
#[derive(Clone)]
pub struct Suite(Inner);

impl CipherSuiteProvider for Suite {
    type Error = InnerError;
    type HpkeContextS = <Inner as CipherSuiteProvider>::HpkeContextS;
    type HpkeContextR = <Inner as CipherSuiteProvider>::HpkeContextR;

    fn cipher_suite(&self) -> CipherSuite {
        SUITE
    }
    fn hash(&self, data: &[u8]) -> Result<Vec<u8>, InnerError> {
        self.0.hash(data)
    }
    fn mac(&self, key: &[u8], data: &[u8]) -> Result<Vec<u8>, InnerError> {
        self.0.mac(key, data)
    }
    fn aead_seal(
        &self,
        key: &[u8],
        data: &[u8],
        aad: Option<&[u8]>,
        nonce: &[u8],
    ) -> Result<Vec<u8>, InnerError> {
        self.0.aead_seal(key, data, aad, nonce)
    }
    fn aead_open(
        &self,
        key: &[u8],
        ciphertext: &[u8],
        aad: Option<&[u8]>,
        nonce: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, InnerError> {
        self.0.aead_open(key, ciphertext, aad, nonce)
    }
    fn aead_key_size(&self) -> usize {
        self.0.aead_key_size()
    }
    fn aead_nonce_size(&self) -> usize {
        self.0.aead_nonce_size()
    }
    fn kdf_extract(&self, salt: &[u8], ikm: &[u8]) -> Result<Zeroizing<Vec<u8>>, InnerError> {
        self.0.kdf_extract(salt, ikm)
    }
    fn kdf_expand(
        &self,
        prk: &[u8],
        info: &[u8],
        len: usize,
    ) -> Result<Zeroizing<Vec<u8>>, InnerError> {
        self.0.kdf_expand(prk, info, len)
    }
    fn kdf_extract_size(&self) -> usize {
        self.0.kdf_extract_size()
    }
    fn hpke_seal(
        &self,
        remote_key: &HpkePublicKey,
        info: &[u8],
        aad: Option<&[u8]>,
        pt: &[u8],
    ) -> Result<HpkeCiphertext, InnerError> {
        self.0.hpke_seal(remote_key, info, aad, pt)
    }
    fn hpke_seal_psk(
        &self,
        remote_key: &HpkePublicKey,
        info: &[u8],
        aad: Option<&[u8]>,
        pt: &[u8],
        psk: HpkePsk<'_>,
    ) -> Result<HpkeCiphertext, InnerError> {
        self.0.hpke_seal_psk(remote_key, info, aad, pt, psk)
    }
    fn hpke_open(
        &self,
        ciphertext: &HpkeCiphertext,
        local_secret: &HpkeSecretKey,
        local_public: &HpkePublicKey,
        info: &[u8],
        aad: Option<&[u8]>,
    ) -> Result<Zeroizing<Vec<u8>>, InnerError> {
        self.0
            .hpke_open(ciphertext, local_secret, local_public, info, aad)
    }
    fn hpke_open_psk(
        &self,
        ciphertext: &HpkeCiphertext,
        local_secret: &HpkeSecretKey,
        local_public: &HpkePublicKey,
        info: &[u8],
        aad: Option<&[u8]>,
        psk: HpkePsk<'_>,
    ) -> Result<Zeroizing<Vec<u8>>, InnerError> {
        self.0
            .hpke_open_psk(ciphertext, local_secret, local_public, info, aad, psk)
    }
    fn hpke_setup_s(
        &self,
        remote_key: &HpkePublicKey,
        info: &[u8],
    ) -> Result<(Vec<u8>, Self::HpkeContextS), InnerError> {
        self.0.hpke_setup_s(remote_key, info)
    }
    fn hpke_setup_r(
        &self,
        kem_output: &[u8],
        local_secret: &HpkeSecretKey,
        local_public: &HpkePublicKey,
        info: &[u8],
    ) -> Result<Self::HpkeContextR, InnerError> {
        self.0
            .hpke_setup_r(kem_output, local_secret, local_public, info)
    }
    fn kem_derive(&self, ikm: &[u8]) -> Result<(HpkeSecretKey, HpkePublicKey), InnerError> {
        self.0.kem_derive(ikm)
    }
    fn kem_generate(&self) -> Result<(HpkeSecretKey, HpkePublicKey), InnerError> {
        self.0.kem_generate()
    }
    fn kem_public_key_validate(&self, key: &HpkePublicKey) -> Result<(), InnerError> {
        self.0.kem_public_key_validate(key)
    }
    fn random_bytes(&self, out: &mut [u8]) -> Result<(), InnerError> {
        self.0.random_bytes(out)
    }
    fn signature_key_generate(
        &self,
    ) -> Result<(SignatureSecretKey, SignaturePublicKey), InnerError> {
        self.0.signature_key_generate()
    }
    fn signature_key_derive_public(
        &self,
        secret_key: &SignatureSecretKey,
    ) -> Result<SignaturePublicKey, InnerError> {
        self.0.signature_key_derive_public(secret_key)
    }
    fn sign(&self, secret_key: &SignatureSecretKey, data: &[u8]) -> Result<Vec<u8>, InnerError> {
        self.0.sign(secret_key, data)
    }
    fn verify(
        &self,
        public_key: &SignaturePublicKey,
        signature: &[u8],
        data: &[u8],
    ) -> Result<(), InnerError> {
        self.0.verify(public_key, signature, data)
    }
}

#[derive(Clone)]
pub struct Crypto;

impl CryptoProvider for Crypto {
    type CipherSuiteProvider = Suite;

    fn supported_cipher_suites(&self) -> Vec<CipherSuite> {
        vec![SUITE]
    }
    fn cipher_suite_provider(&self, cipher_suite: CipherSuite) -> Option<Suite> {
        if cipher_suite != SUITE {
            return None;
        }
        RustCryptoCipherSuite::new(
            SYMMETRIC,
            HybridKem,
            Kdf::new(SYMMETRIC)?,
            Aead::new(SYMMETRIC)?,
        )
        .map(Suite)
    }
}

type Config = mls_rs::client_builder::WithMlsRules<
    DefaultMlsRules,
    WithCryptoProvider<Crypto, WithIdentityProvider<BasicIdentityProvider, BaseConfig>>,
>;

pub struct MlsRs {
    client: Client<Config>,
    pin: Pin,
    group: Option<Group<Config>>,
}

fn message(bytes: &[u8]) -> Result<MlsMessage, String> {
    MlsMessage::from_bytes(bytes).map_err(|e| format!("{e:?}"))
}

fn identifier(credential: &Credential) -> Vec<u8> {
    credential.as_basic().unwrap().identifier().to_vec()
}

impl MlsRs {
    pub fn new(identity: &[u8]) -> Self {
        let provider = Crypto.cipher_suite_provider(SUITE).unwrap();
        let (secret, public) = provider.signature_key_generate().unwrap();
        let credential = BasicCredential::new(identity.to_vec()).into_credential();
        let pin = (identity.to_vec(), public.as_bytes().to_vec());
        let rules = DefaultMlsRules::new()
            .with_commit_options(CommitOptions::new().with_ratchet_tree_extension(true))
            .with_encryption_options(EncryptionOptions::new(true, Default::default()));
        let client = Client::builder()
            .identity_provider(BasicIdentityProvider)
            .crypto_provider(Crypto)
            .mls_rules(rules)
            .signing_identity(SigningIdentity::new(credential, public), secret, SUITE)
            .build();
        Self {
            client,
            pin,
            group: None,
        }
    }
    fn group(&mut self) -> &mut Group<Config> {
        self.group.as_mut().unwrap()
    }
    fn check_roster(&self, others: &[Pin]) -> Result<(), String> {
        let mut expected = others.to_vec();
        expected.push(self.pin.clone());
        expected.sort();
        let mut actual: Vec<Pin> = self
            .group
            .as_ref()
            .unwrap()
            .roster()
            .members_iter()
            .map(|m| {
                (
                    identifier(&m.signing_identity.credential),
                    m.signing_identity.signature_key.as_bytes().to_vec(),
                )
            })
            .collect();
        actual.sort();
        (actual == expected)
            .then_some(())
            .ok_or_else(|| "roster differs".to_string())
    }
}

impl Peer for MlsRs {
    fn name(&self) -> &'static str {
        "mls-rs-0.58.2"
    }
    fn pin(&self) -> Pin {
        self.pin.clone()
    }
    fn key_package(&mut self) -> Vec<u8> {
        // The SDK exchanges bare KeyPackages, mls-rs wraps them in an MLSMessage
        // (version and wire format, 4 bytes, RFC 9420 section 6).
        let wrapped = self
            .client
            .generate_key_package_message(Default::default(), Default::default(), None)
            .unwrap()
            .to_bytes()
            .unwrap();
        assert_eq!(wrapped[..4], [0, 1, 0, 5]);
        wrapped[4..].to_vec()
    }
    fn open(&mut self, invited: &[(Pin, Vec<u8>)]) -> (Vec<u8>, Vec<u8>) {
        let mut group = self
            .client
            .create_group_with_id(GROUP.to_vec(), Default::default(), Default::default(), None)
            .unwrap();
        let mut builder = group.commit_builder();
        for (_, key_package) in invited {
            builder = builder.add_member(wrap(key_package)).unwrap();
        }
        let output = builder.build().unwrap();
        group.apply_pending_commit().unwrap();
        self.group = Some(group);
        (
            output.commit_message.to_bytes().unwrap(),
            output.welcome_messages[0].to_bytes().unwrap(),
        )
    }
    fn join(&mut self, welcome: &[u8], others: &[Pin]) -> Result<(), String> {
        let (group, _) = self
            .client
            .join_group(None, &message(welcome)?, None)
            .map_err(|e| format!("{e:?}"))?;
        self.group = Some(group);
        self.check_roster(others)
    }
    fn add(&mut self, _: &Pin, key_package: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let output = self
            .group()
            .commit_builder()
            .add_member(wrap(key_package))
            .unwrap()
            .build()
            .unwrap();
        self.group().apply_pending_commit().unwrap();
        (
            output.commit_message.to_bytes().unwrap(),
            output.welcome_messages[0].to_bytes().unwrap(),
        )
    }
    fn remove(&mut self, pin: &Pin) -> Vec<u8> {
        let index = self.group().member_with_identity(&pin.0).unwrap().index;
        let output = self
            .group()
            .commit_builder()
            .remove_member(index)
            .unwrap()
            .build()
            .unwrap();
        self.group().apply_pending_commit().unwrap();
        output.commit_message.to_bytes().unwrap()
    }
    fn update(&mut self) -> Vec<u8> {
        // An empty Commit carries an UpdatePath (RFC 9420 section 12.4).
        let output = self.group().commit(Vec::new()).unwrap();
        self.group().apply_pending_commit().unwrap();
        output.commit_message.to_bytes().unwrap()
    }
    fn receive_commit(&mut self, commit: &[u8], others: &[Pin]) -> Result<(), String> {
        let commit = message(commit)?;
        match self
            .group()
            .process_incoming_message(commit)
            .map_err(|e| format!("{e:?}"))?
        {
            ReceivedMessage::Commit(_) => self.check_roster(others),
            _ => Err("not a Commit".into()),
        }
    }
    fn send(&mut self, body: &[u8]) -> Vec<u8> {
        self.group()
            .encrypt_application_message(body, Vec::new())
            .unwrap()
            .to_bytes()
            .unwrap()
    }
    fn receive(&mut self, wire: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String> {
        let wire = message(wire)?;
        let ReceivedMessage::ApplicationMessage(received) = self
            .group()
            .process_incoming_message(wire)
            .map_err(|e| format!("{e:?}"))?
        else {
            return Err("not an application message".into());
        };
        let sender = self.group().member_at_index(received.sender_index).unwrap();
        Ok((
            received.data().to_vec(),
            identifier(&sender.signing_identity.credential),
        ))
    }
    fn export(&mut self, label: &str, context: &[u8], length: usize) -> Vec<u8> {
        self.group()
            .export_secret(label.as_bytes(), context, length)
            .unwrap()
            .as_bytes()
            .to_vec()
    }
    fn epoch(&self) -> u64 {
        self.group.as_ref().unwrap().current_epoch()
    }
}

fn wrap(key_package: &[u8]) -> MlsMessage {
    message(&[&[0, 1, 0, 5], key_package].concat()).unwrap()
}

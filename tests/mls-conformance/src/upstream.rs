/*
 * chrono-protocol
 * upstream.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/23.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Unmodified upstream OpenMLS 0.10.0 with its libcrux provider. It shares neither the
//! SDK's vendored crates nor its cryptographic backend (RustCrypto, dalek, AWS-LC).
use crate::{Peer, Pin, GROUP};
use openmls::prelude::{tls_codec::*, *};
use openmls_basic_credential::SignatureKeyPair;
use openmls_libcrux_crypto::Provider;
use openmls_traits::OpenMlsProvider;

const SUITE: Ciphersuite = Ciphersuite::MLS_128_MLKEM768X25519_AES128GCM_SHA256_Ed25519;

pub struct Upstream {
    provider: Provider,
    signer: SignatureKeyPair,
    identity: Vec<u8>,
    group: Option<MlsGroup>,
}

fn capabilities() -> Capabilities {
    // 0.10.0 advertises nothing by default; 0.9.2 listed the basic credential.
    Capabilities::builder()
        .ciphersuites(vec![SUITE])
        .credentials(vec![CredentialType::Basic])
        .build()
}

impl Upstream {
    pub fn new(identity: &[u8]) -> Self {
        assert_eq!(u16::from(SUITE), crate::SUITE);
        Self {
            provider: Provider::new().unwrap(),
            signer: SignatureKeyPair::new(SUITE.signature_algorithm()).unwrap(),
            identity: identity.to_vec(),
            group: None,
        }
    }
    fn credential(&self) -> CredentialWithKey {
        CredentialWithKey {
            credential: BasicCredential::new(self.identity.clone()).into(),
            signature_key: self.signer.to_public_vec().into(),
        }
    }
    fn package(&self, bytes: &[u8]) -> KeyPackage {
        KeyPackageIn::tls_deserialize_exact(bytes)
            .unwrap()
            .validate(self.provider.crypto(), ProtocolVersion::Mls10)
            .unwrap()
    }
    fn process(&mut self, wire: &[u8]) -> Result<ProcessedMessage, String> {
        let message = MlsMessageIn::tls_deserialize_exact(wire)
            .map_err(|e| format!("{e:?}"))?
            .try_into_protocol_message()
            .map_err(|e| format!("{e:?}"))?;
        self.group
            .as_mut()
            .unwrap()
            .process_message(&self.provider, message)
            .map_err(|e| format!("{e:?}"))
    }
    fn merge(&mut self) {
        self.group
            .as_mut()
            .unwrap()
            .merge_pending_commit(&self.provider)
            .unwrap();
    }
    fn pins(&self) -> Vec<Pin> {
        let own = self.pin();
        let mut pins: Vec<Pin> = self
            .group
            .as_ref()
            .unwrap()
            .members()
            .map(|m| (m.credential.serialized_content().to_vec(), m.signature_key))
            .filter(|pin| *pin != own)
            .collect();
        pins.sort();
        pins
    }
}

fn wire(message: &MlsMessageOut) -> Vec<u8> {
    message.tls_serialize_detached().unwrap()
}

fn same(actual: &[Pin], expected: &[Pin]) -> Result<(), String> {
    let mut expected = expected.to_vec();
    expected.sort();
    (actual == expected)
        .then_some(())
        .ok_or_else(|| "roster differs".to_string())
}

impl Peer for Upstream {
    fn name(&self) -> &'static str {
        "openmls-0.10.0-libcrux"
    }
    fn pin(&self) -> Pin {
        (self.identity.clone(), self.signer.to_public_vec())
    }
    fn key_package(&mut self) -> Vec<u8> {
        KeyPackage::builder()
            .leaf_node_capabilities(capabilities())
            .build(SUITE, &self.provider, &self.signer, self.credential())
            .unwrap()
            .key_package()
            .tls_serialize_detached()
            .unwrap()
    }
    fn open(&mut self, invited: &[(Pin, Vec<u8>)]) -> (Vec<u8>, Vec<u8>) {
        let config = MlsGroupCreateConfig::builder()
            .ciphersuite(SUITE)
            .capabilities(capabilities())
            .use_ratchet_tree_extension(true)
            .wire_format_policy(PURE_CIPHERTEXT_WIRE_FORMAT_POLICY)
            .build();
        let mut group = MlsGroup::new_with_group_id(
            &self.provider,
            &self.signer,
            &config,
            GroupId::from_slice(&GROUP),
            self.credential(),
        )
        .unwrap();
        let packages: Vec<_> = invited.iter().map(|(_, kp)| self.package(kp)).collect();
        let (commit, welcome, _) = group
            .add_members(&self.provider, &self.signer, &packages)
            .unwrap();
        self.group = Some(group);
        self.merge();
        (wire(&commit), wire(&welcome))
    }
    fn join(&mut self, welcome: &[u8], others: &[Pin]) -> Result<(), String> {
        let MlsMessageBodyIn::Welcome(welcome) = MlsMessageIn::tls_deserialize_exact(welcome)
            .map_err(|e| format!("{e:?}"))?
            .extract()
        else {
            return Err("not a Welcome".into());
        };
        let config = MlsGroupJoinConfig::builder()
            .wire_format_policy(PURE_CIPHERTEXT_WIRE_FORMAT_POLICY)
            .use_ratchet_tree_extension(true)
            .build();
        self.group = Some(
            StagedWelcome::new_from_welcome(&self.provider, &config, welcome, None)
                .map_err(|e| format!("{e:?}"))?
                .into_group(&self.provider)
                .map_err(|e| format!("{e:?}"))?,
        );
        same(&self.pins(), others)
    }
    fn add(&mut self, _: &Pin, key_package: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let package = self.package(key_package);
        let (commit, welcome, _) = self
            .group
            .as_mut()
            .unwrap()
            .add_members(&self.provider, &self.signer, &[package])
            .unwrap();
        self.merge();
        (wire(&commit), wire(&welcome))
    }
    fn remove(&mut self, pin: &Pin) -> Vec<u8> {
        let group = self.group.as_mut().unwrap();
        let index = group
            .members()
            .find(|m| m.credential.serialized_content() == pin.0)
            .unwrap()
            .index;
        let (commit, _, _) = group
            .remove_members(&self.provider, &self.signer, &[index])
            .unwrap();
        self.merge();
        wire(&commit)
    }
    fn update(&mut self) -> Vec<u8> {
        let (commit, _, _) = self
            .group
            .as_mut()
            .unwrap()
            .self_update(&self.provider, &self.signer, LeafNodeParameters::default())
            .unwrap()
            .into_contents();
        self.merge();
        wire(&commit)
    }
    fn receive_commit(&mut self, commit: &[u8], others: &[Pin]) -> Result<(), String> {
        let ProcessedMessageContent::StagedCommitMessage(staged) =
            self.process(commit)?.into_content()
        else {
            return Err("not a Commit".into());
        };
        self.group
            .as_mut()
            .unwrap()
            .merge_staged_commit(&self.provider, *staged)
            .map_err(|e| format!("{e:?}"))?;
        same(&self.pins(), others)
    }
    fn send(&mut self, body: &[u8]) -> Vec<u8> {
        let message = self
            .group
            .as_mut()
            .unwrap()
            .create_message(&self.provider, &self.signer, body)
            .unwrap();
        wire(&message)
    }
    fn receive(&mut self, message: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String> {
        let processed = self.process(message)?;
        let sender = processed.credential().serialized_content().to_vec();
        let ProcessedMessageContent::ApplicationMessage(body) = processed.into_content() else {
            return Err("not an application message".into());
        };
        Ok((body.into_bytes(), sender))
    }
    fn export(&mut self, label: &str, context: &[u8], length: usize) -> Vec<u8> {
        let group = self.group.as_ref().unwrap();
        let secret = group
            .export_secret(self.provider.crypto(), label, context, length)
            .unwrap();
        secret.as_slice().to_vec()
    }
    fn epoch(&self) -> u64 {
        self.group.as_ref().unwrap().epoch().as_u64()
    }
}

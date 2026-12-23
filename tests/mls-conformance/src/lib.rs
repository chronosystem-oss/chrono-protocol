/*
 * chrono-protocol
 * lib.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/23.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Three MLS members behind one trait: this SDK, unmodified OpenMLS 0.10.0 and mls-rs.
//! Only serialized MLS messages cross between them. Test code with dummy identities.
pub mod chrono;
pub mod mls_rs_peer;
pub mod upstream;

/// MLS_128_MLKEM768X25519_AES128GCM_SHA256_Ed25519.
pub const SUITE: u16 = 0x0010;
pub const GROUP: [u8; 16] = [42; 16];

/// Credential identity and Ed25519 public key of a member.
pub type Pin = (Vec<u8>, Vec<u8>);

/// The identity format the SDK requires. It is an opaque basic credential to the others.
pub fn identity(account: u8) -> Vec<u8> {
    chrono_protocol_mls::binding::CredentialBinding {
        environment: 1,
        account: [account; 16],
        device: [account + 100; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}

/// One group member. Every argument and result is a wire format of RFC 9420.
/// `Err` means the implementation refused the input.
pub trait Peer {
    fn name(&self) -> &'static str;
    fn pin(&self) -> Pin;
    fn key_package(&mut self) -> Vec<u8>;
    /// Creates `GROUP` with the invited members; returns (Commit, Welcome).
    fn open(&mut self, invited: &[(Pin, Vec<u8>)]) -> (Vec<u8>, Vec<u8>);
    fn join(&mut self, welcome: &[u8], others: &[Pin]) -> Result<(), String>;
    /// Adds one member and applies the Commit; returns (Commit, Welcome).
    fn add(&mut self, member: &Pin, key_package: &[u8]) -> (Vec<u8>, Vec<u8>);
    fn remove(&mut self, member: &Pin) -> Vec<u8>;
    fn update(&mut self) -> Vec<u8>;
    /// Applies another member's Commit. `others` is the roster afterwards.
    fn receive_commit(&mut self, commit: &[u8], others: &[Pin]) -> Result<(), String>;
    fn send(&mut self, body: &[u8]) -> Vec<u8>;
    /// Returns the plaintext and the sender's credential identity.
    fn receive(&mut self, message: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String>;
    fn export(&mut self, label: &str, context: &[u8], length: usize) -> Vec<u8>;
    fn epoch(&self) -> u64;
}

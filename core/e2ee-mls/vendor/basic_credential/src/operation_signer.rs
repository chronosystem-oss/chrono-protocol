// Created by Kimiharu Miyakoshi on 2026/10/25.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: MIT
//! Parsed keys may move from a borrowed operation into an opaque Snapshot-local
//! owner. No global, persisted, cloneable or debug-printable key cache exists.
use super::SignatureKeyPair;
#[path = "operation_signer_key.rs"]
mod key;
use key::ParsedEd25519Key;
use openmls_traits::{
    signatures::{Signer, SignerError},
    types::SignatureScheme,
};
#[cfg(test)]
use std::cell::Cell;
use std::cell::{Cell as UsedCell, OnceCell};

/// Move-only validated Ed25519 key. Construction is possible only after a
/// successful source seed/public check inside OperationSigner. No serde/Debug.
/// Dalek fallback zeroizes; supported native targets own one Zeroizing source
/// seed proof plus a private EVP pair whose last-ref Drop uses default cleanse.
pub struct PreparedOperationSignerKey {
    key: ParsedEd25519Key,
}
// Dalek has a compile-checked zeroizing Drop. Supported native AWS owns a
// Zeroizing seed plus EVP last-ref free through the default cleansing allocator.
// No allocator hook or exported private-EVP clone is permitted by this backend contract.
const _: fn() = || {
    fn require_drop<T: zeroize::ZeroizeOnDrop>() {}
    require_drop::<ed25519_dalek::SigningKey>();
};
impl zeroize::ZeroizeOnDrop for PreparedOperationSignerKey {}
impl PreparedOperationSignerKey {
    /// Verify the complete current source BEFORE reusing a key. In particular,
    /// equal public metadata alone never permits an inconsistent seed to sign.
    pub fn matches_source(&self, source: &SignatureKeyPair) -> bool {
        self.key.matches_source(source)
    }
}

/// Operation-local borrowed signer. The source cannot be modified while this
/// borrow exists. Dalek fallback zeroizes, or AWS last-ref Drop cleanses its
/// private allocation plus the explicit seed proof. Source serde/TLS is untouched.
pub struct OperationSigner<'a> {
    source: &'a SignatureKeyPair,
    parsed: OnceCell<Result<ParsedEd25519Key, SignerError>>,
    used: UsedCell<bool>,
    #[cfg(test)]
    derivation_attempts: Cell<usize>,
}
impl<'a> OperationSigner<'a> {
    pub(crate) fn new(source: &'a SignatureKeyPair) -> Self {
        Self {
            source,
            parsed: OnceCell::new(),
            used: UsedCell::new(false),
            #[cfg(test)]
            derivation_attempts: Cell::new(0),
        }
    }
    /// Consume an opaque validated key only when it matches this exact source.
    /// Mismatches are rejected before any signature can be created.
    pub fn with_prepared(
        source: &'a SignatureKeyPair,
        prepared: PreparedOperationSignerKey,
    ) -> Result<Self, SignerError> {
        if !prepared.matches_source(source) {
            return Err(SignerError::SigningError);
        }
        let operation = Self::new(source);
        let _ = operation.parsed.set(Ok(prepared.key));
        Ok(operation)
    }

    /// Move out only a key that actually signed successfully in this operation.
    /// No signature means no newly prepared key can escape to a successor.
    pub fn into_prepared_key(self) -> Option<PreparedOperationSignerKey> {
        if !self.used.get() {
            return None;
        }
        self.parsed
            .into_inner()?
            .ok()
            .map(|key| PreparedOperationSignerKey { key })
    }

    fn ed25519_key(&self) -> Result<&ParsedEd25519Key, SignerError> {
        match self.parsed.get_or_init(|| {
            #[cfg(test)]
            self.derivation_attempts
                .set(self.derivation_attempts.get() + 1);
            ParsedEd25519Key::new(self.source)
        }) {
            Ok(key) => Ok(key),
            Err(error) => Err(*error),
        }
    }
}
impl Signer for OperationSigner<'_> {
    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignerError> {
        if self.source.signature_scheme != SignatureScheme::ED25519 {
            return self.source.sign(payload);
        }
        let signature = self.ed25519_key()?.sign(self.source, payload)?;
        self.used.set(true);
        Ok(signature)
    }
    fn signature_scheme(&self) -> SignatureScheme {
        self.source.signature_scheme
    }
}

#[cfg(test)]
#[path = "operation_signer_tests.rs"]
mod tests;

// Created by Kimiharu Miyakoshi on 2026/10/25.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: MIT
//! Native target-limited validated signing key; no serde, Debug, Clone or global cache.
use super::super::SignatureKeyPair;
#[cfg(all(
    feature = "native-aws-ed25519",
    all(
        target_arch = "aarch64",
        any(target_os = "macos", target_os = "ios", target_os = "android")
    )
))]
use aws_lc_rs::signature::KeyPair;
#[cfg(not(all(
    feature = "native-aws-ed25519",
    all(
        target_arch = "aarch64",
        any(target_os = "macos", target_os = "ios", target_os = "android")
    )
)))]
use ed25519_dalek::Signer as _;
use openmls_traits::{signatures::SignerError, types::SignatureScheme};
use subtle::ConstantTimeEq;
#[cfg(test)]
std::thread_local! { static KEY_SIGN_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
#[cfg(test)]
pub(super) fn test_sign_calls() -> usize {
    KEY_SIGN_CALLS.with(std::cell::Cell::get)
}

pub(super) enum ParsedEd25519Key {
    #[cfg(not(all(
        feature = "native-aws-ed25519",
        all(
            target_arch = "aarch64",
            any(target_os = "macos", target_os = "ios", target_os = "android")
        )
    )))]
    Dalek(ed25519_dalek::SigningKey),
    #[cfg(all(
        feature = "native-aws-ed25519",
        all(
            target_arch = "aarch64",
            any(target_os = "macos", target_os = "ios", target_os = "android")
        )
    ))]
    Aws(AwsValidatedKey),
}
/// The stored seed exists only to prove each current source matches the C key.
/// Default EVP ownership Drop reaches AWS-LC's cleansing allocator on last ref.
/// Do not export/clone PublicKey: it may share the private EVP allocation.
#[cfg(all(
    feature = "native-aws-ed25519",
    all(
        target_arch = "aarch64",
        any(target_os = "macos", target_os = "ios", target_os = "android")
    )
))]
pub(super) struct AwsValidatedKey {
    pair: aws_lc_rs::signature::Ed25519KeyPair,
    seed: zeroize::Zeroizing<[u8; 32]>,
    public: [u8; 32],
}
// Explicitly observe the native seed proof's erasure before its owner releases
// the EVP key. EVP allocation cleansing remains AWS-LC's ownership contract.
#[cfg(all(feature="native-aws-ed25519", target_arch="aarch64", any(target_os="macos",target_os="ios",target_os="android")))]
impl Drop for AwsValidatedKey {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.seed.zeroize();
        #[cfg(test)]
        SEED_WIPE.with(|probe| probe.set((probe.get().0+1,self.seed.iter().all(|byte| *byte==0))));
    }
}
#[cfg(all(test,feature="native-aws-ed25519",target_arch="aarch64",any(target_os="macos",target_os="ios",target_os="android")))]
std::thread_local! { static SEED_WIPE: std::cell::Cell<(usize,bool)> = const {std::cell::Cell::new((0,false))}; }
impl ParsedEd25519Key {
    pub(super) fn new(source: &SignatureKeyPair) -> Result<Self, SignerError> {
        if source.signature_scheme != SignatureScheme::ED25519 {
            return Err(SignerError::SigningError);
        }
        #[cfg(all(
            feature = "native-aws-ed25519",
            all(
                target_arch = "aarch64",
                any(target_os = "macos", target_os = "ios", target_os = "android")
            )
        ))]
        {
            let seed: &[u8; 32] = source
                .private
                .as_slice()
                .try_into()
                .map_err(|_| SignerError::SigningError)?;
            let public: &[u8; 32] = source
                .public
                .as_slice()
                .try_into()
                .map_err(|_| SignerError::SigningError)?;
            // This official constructor derives and compares BEFORE any sign call.
            let pair = aws_lc_rs::signature::Ed25519KeyPair::from_seed_and_public_key(seed, public)
                .map_err(|_| SignerError::SigningError)?;
            if !bool::from(pair.public_key().as_ref().ct_eq(public.as_slice())) {
                return Err(SignerError::SigningError);
            }
            Ok(Self::Aws(AwsValidatedKey {
                pair,
                seed: zeroize::Zeroizing::new(*seed),
                public: *public,
            }))
        }
        #[cfg(not(all(
            feature = "native-aws-ed25519",
            all(
                target_arch = "aarch64",
                any(target_os = "macos", target_os = "ios", target_os = "android")
            )
        )))]
        {
            let key = ed25519_dalek::SigningKey::try_from(source.private.as_slice())
                .map_err(|_| SignerError::SigningError)?;
            if !bool::from(
                key.verifying_key()
                    .as_bytes()
                    .as_slice()
                    .ct_eq(source.public.as_slice()),
            ) {
                return Err(SignerError::SigningError);
            }
            Ok(Self::Dalek(key))
        }
    }
    pub(super) fn matches_source(&self, source: &SignatureKeyPair) -> bool {
        if source.signature_scheme != SignatureScheme::ED25519
            || source.private.as_slice().len() != 32
            || source.public.len() != 32
        {
            return false;
        }
        match self {
            #[cfg(not(all(
                feature = "native-aws-ed25519",
                all(
                    target_arch = "aarch64",
                    any(target_os = "macos", target_os = "ios", target_os = "android")
                )
            )))]
            Self::Dalek(key) => {
                bool::from(key.as_bytes().as_slice().ct_eq(source.private.as_slice()))
                    && bool::from(
                        key.verifying_key()
                            .as_bytes()
                            .as_slice()
                            .ct_eq(source.public.as_slice()),
                    )
            }
            #[cfg(all(
                feature = "native-aws-ed25519",
                all(
                    target_arch = "aarch64",
                    any(target_os = "macos", target_os = "ios", target_os = "android")
                )
            ))]
            Self::Aws(key) => {
                bool::from(key.seed.as_slice().ct_eq(source.private.as_slice()))
                    && bool::from(key.public.as_slice().ct_eq(source.public.as_slice()))
            }
        }
    }
    pub(super) fn sign(
        &self,
        source: &SignatureKeyPair,
        payload: &[u8],
    ) -> Result<Vec<u8>, SignerError> {
        // Validate source on EACH signature, including repeated payloads/cache hits.
        if !self.matches_source(source) {
            return Err(SignerError::SigningError);
        }
        #[cfg(test)]
        KEY_SIGN_CALLS.with(|count| count.set(count.get() + 1));
        match self {
            #[cfg(not(all(
                feature = "native-aws-ed25519",
                all(
                    target_arch = "aarch64",
                    any(target_os = "macos", target_os = "ios", target_os = "android")
                )
            )))]
            Self::Dalek(key) => Ok(key.sign(payload).to_bytes().to_vec()),
            #[cfg(all(
                feature = "native-aws-ed25519",
                all(
                    target_arch = "aarch64",
                    any(target_os = "macos", target_os = "ios", target_os = "android")
                )
            ))]
            Self::Aws(key) => key
                .pair
                .try_sign(payload)
                .map(|signature| signature.as_ref().to_vec())
                .map_err(|_| SignerError::SigningError),
        }
    }
}

#[cfg(all(test,feature="native-aws-ed25519",target_arch="aarch64",any(target_os="macos",target_os="ios",target_os="android")))]
mod drop_tests {
    use super::*;
    #[test]
    fn native_prepared_owner_wipes_seed_before_release() {
        SEED_WIPE.with(|probe| probe.set((0,false)));
        let source=SignatureKeyPair::new(SignatureScheme::ED25519).unwrap();
        let parsed=ParsedEd25519Key::new(&source).unwrap();
        assert!(matches!(&parsed,ParsedEd25519Key::Aws(_)));
        let owner=super::super::PreparedOperationSignerKey {key:parsed};
        let mut slot=Some(owner);
        let moved=slot.take().unwrap();
        drop(slot);
        SEED_WIPE.with(|probe| assert_eq!(probe.get().0,0));
        drop(moved);
        SEED_WIPE.with(|probe| assert_eq!(probe.get(),(1,true)));
    }
}

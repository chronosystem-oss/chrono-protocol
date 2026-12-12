/*
 * chrono-protocol
 * types.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/12.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Fixed-size identifiers and public keys of the pairwise statements, one type per
//! meaning, so a head ID cannot be passed where a subidentity ID is expected.
//! Each is `#[serde(transparent)]`: the JSON form stays a plain byte array and the
//! canonical bytes stay the raw value.

use serde::{Deserialize, Serialize};

macro_rules! fixed_bytes {
    ($(#[$doc:meta])* $name:ident, $len:literal) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub [u8; $len]);

        impl $name {
            pub const LEN: usize = $len;
            /// All zero bytes: never a valid value in these statements.
            pub fn is_zero(&self) -> bool {
                self.0 == [0; $len]
            }
            pub const fn as_bytes(&self) -> &[u8; $len] {
                &self.0
            }
        }

        impl From<[u8; $len]> for $name {
            fn from(bytes: [u8; $len]) -> Self {
                Self(bytes)
            }
        }

        impl TryFrom<&[u8]> for $name {
            type Error = crate::Error;
            /// Fails with `InvalidInput` unless the slice has exactly the length.
            fn try_from(bytes: &[u8]) -> crate::Result<Self> {
                <[u8; $len]>::try_from(bytes).map(Self).map_err(|_| crate::Error::InvalidInput)
            }
        }

        impl AsRef<[u8]> for $name {
            fn as_ref(&self) -> &[u8] {
                &self.0
            }
        }
    };
}

fixed_bytes!(
    /// The account (user) of a credential.
    AccountId,
    16
);
fixed_bytes!(
    /// The device of a credential.
    DeviceId,
    16
);
fixed_bytes!(
    /// A head (global identity head) of an account.
    HeadId,
    16
);
fixed_bytes!(
    /// A subidentity under a head.
    SubidentityId,
    16
);
fixed_bytes!(
    /// A pairwise session scope (also the intent ID of the next scope).
    ScopeId,
    16
);
fixed_bytes!(
    /// A conversation thread.
    ThreadId,
    16
);
fixed_bytes!(
    /// A transition plan.
    PlanId,
    16
);
fixed_bytes!(
    /// A one-time operation (replay key of a signed statement).
    OperationId,
    16
);
fixed_bytes!(
    /// A prekey batch.
    BatchId,
    16
);
fixed_bytes!(
    /// One prekey in a batch.
    KeyId,
    16
);
fixed_bytes!(
    /// An Ed25519 public key.
    Ed25519Public,
    32
);
fixed_bytes!(
    /// A Curve25519 public key.
    Curve25519Public,
    32
);
fixed_bytes!(
    /// A 32-byte freshness nonce.
    Nonce,
    32
);
fixed_bytes!(
    /// A SHA-256 digest of canonical bytes.
    Sha256Digest,
    32
);

/// A protocol profile name, such as [`crate::PROFILE`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Profile(pub String);

impl Profile {
    /// The only profile these statements accept.
    pub fn current() -> Self {
        Self(crate::PROFILE.to_owned())
    }
    pub fn is_current(&self) -> bool {
        self.0 == crate::PROFILE
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for Profile {
    fn from(name: &str) -> Self {
        Self(name.to_owned())
    }
}

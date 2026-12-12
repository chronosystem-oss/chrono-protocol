/*
 * chrono-protocol
 * secret_bytes.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/07.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Deserializes secret byte arrays without leaving partial copies on the heap.
//!
//! serde's `Vec<u8>` grows by reallocation, and a JSON array gives no length
//! hint, so every growth step frees a smaller buffer holding a prefix of the
//! secret. Here each growth copies into a new buffer and wipes the old one, and
//! a partially read value is wiped on error. The accepted input is unchanged:
//! a sequence of integers 0..=255. Tests: `e2ee-mls/ffi/tests/secret_bytes.rs`
//! (this crate has no JSON dependency) and `heap_residue.rs`.
use serde::de::{Deserializer, SeqAccess, Visitor};
use std::fmt;
use zeroize::{Zeroize, Zeroizing};

const INITIAL: usize = 64;
const HINT_LIMIT: usize = 4096;

struct SecretBytesVisitor;

impl<'de> Visitor<'de> for SecretBytesVisitor {
    type Value = Vec<u8>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a sequence of bytes")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<u8>, A::Error> {
        let capacity = seq.size_hint().unwrap_or(INITIAL).clamp(1, HINT_LIMIT);
        let mut out = Zeroizing::new(Vec::with_capacity(capacity));
        while let Some(byte) = seq.next_element::<u8>()? {
            if out.len() == out.capacity() {
                let mut grown = Vec::with_capacity(out.capacity().saturating_mul(2));
                grown.extend_from_slice(&out);
                let mut old = std::mem::replace(&mut *out, grown);
                old.zeroize();
            }
            out.push(byte);
        }
        Ok(std::mem::take(&mut *out))
    }
}

/// `#[serde(deserialize_with = "secret_bytes::deserialize")]` for `Vec<u8>`.
pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    deserializer.deserialize_seq(SecretBytesVisitor)
}

struct OptionVisitor;

impl<'de> Visitor<'de> for OptionVisitor {
    type Value = Option<Vec<u8>>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("null or a sequence of bytes")
    }

    fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserialize(deserializer).map(Some)
    }
}

/// `#[serde(default, deserialize_with = "secret_bytes::deserialize_option")]`
/// for `Option<Vec<u8>>`; `null` and a missing field both give `None`.
pub fn deserialize_option<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<u8>>, D::Error> {
    deserializer.deserialize_option(OptionVisitor)
}

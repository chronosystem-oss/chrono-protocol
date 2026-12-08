/*
 * chrono-protocol
 * history06_json.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/27.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Dedicated bounded JSON construction; protocol private models do not derive Deserialize.
use crate::{history06_archive::Limits, Error, Result, SensitiveBuffer};
use chrono_protocol_codec::history06::*;
use serde::{
    de::{Error as DeError, IgnoredAny, SeqAccess, Visitor},
    Deserialize, Deserializer,
};
use std::{fmt, marker::PhantomData};
pub(crate) const MAX_JSON: usize = 256 * 1024;
struct Bytes<const N: usize>(Vec<u8>);
impl<const N: usize> Drop for Bytes<N> {
    fn drop(&mut self) {
        crate::sodium::wipe(&mut self.0);
    }
}
impl<const N: usize> Bytes<N> {
    fn take(mut self) -> Vec<u8> {
        std::mem::take(&mut self.0)
    }
}
impl<'de, const N: usize> Deserialize<'de> for Bytes<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        struct V<const N: usize>;
        impl<'de, const N: usize> Visitor<'de> for V<N> {
            type Value = Bytes<N>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "bounded byte array")
            }
            fn visit_seq<A: SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                let mut bytes = SensitiveBuffer(Vec::with_capacity(N));
                loop {
                    if bytes.0.len() == N {
                        if seq.next_element::<IgnoredAny>()?.is_some() {
                            return Err(A::Error::custom("byte limit"));
                        }
                        break;
                    }
                    let Some(byte) = seq.next_element::<u8>()? else {
                        break;
                    };
                    bytes.0.push(byte);
                }
                Ok(Bytes(std::mem::take(&mut bytes.0)))
            }
        }
        deserializer.deserialize_seq(V::<N>)
    }
}
struct List<T, const N: usize>(Vec<T>);
impl<'de, T: Deserialize<'de>, const N: usize> Deserialize<'de> for List<T, N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        struct V<T, const N: usize>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>, const N: usize> Visitor<'de> for V<T, N> {
            type Value = List<T, N>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "bounded record array")
            }
            fn visit_seq<A: SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                let mut values = Vec::new();
                loop {
                    if values.len() == N {
                        if seq.next_element::<IgnoredAny>()?.is_some() {
                            return Err(A::Error::custom("record limit"));
                        }
                        break;
                    }
                    let Some(value) = seq.next_element::<T>()? else {
                        break;
                    };
                    values.push(value);
                }
                Ok(List(values))
            }
        }
        deserializer.deserialize_seq(V::<T, N>(PhantomData))
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IncludedJson {
    local_reference: Bytes<16>,
    measured_length: u64,
    measured_sha256: Bytes<32>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MissingJson {
    reason: i32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RepresentationJson {
    role: i32,
    included: Option<IncludedJson>,
    missing: Option<MissingJson>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AttachmentJson {
    original_attachment_id: String,
    file_name: String,
    mime_type: String,
    declared_length: Option<u64>,
    historical_sha256: Option<Bytes<32>>,
    width: u32,
    height: u32,
    original: Option<RepresentationJson>,
    preview: Option<RepresentationJson>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MessageJson {
    schema_version: u32,
    common_history_v1: Bytes<32768>,
    archive_local_id: Bytes<16>,
    legacy_attachments: List<AttachmentJson, 6>,
    legacy_origin: i32,
    unresolved_attachment_count: u32,
}
impl RepresentationJson {
    fn value(self) -> LegacyRepresentation {
        LegacyRepresentation {
            role: self.role,
            included: self.included.map(|v| LegacyIncluded {
                local_reference: v.local_reference.take(),
                measured_length: v.measured_length,
                measured_sha256: v.measured_sha256.take(),
            }),
            missing: self.missing.map(|v| LegacyMissing { reason: v.reason }),
        }
    }
}
pub(crate) fn decode(bytes: &[u8], limits: Limits) -> Result<History06Message> {
    if bytes.is_empty() || bytes.len() > MAX_JSON {
        return Err(Error::Input);
    }
    let value: MessageJson = serde_json::from_slice(bytes).map_err(|_| Error::Rejected)?;
    let value = History06Message {
        schema_version: value.schema_version,
        common_history_v1: value.common_history_v1.take(),
        archive_local_id: value.archive_local_id.take(),
        legacy_origin: value.legacy_origin,
        unresolved_attachment_count: value.unresolved_attachment_count,
        legacy_attachments: value
            .legacy_attachments
            .0
            .into_iter()
            .map(|v| LegacyAttachment {
                original_attachment_id: v.original_attachment_id,
                file_name: v.file_name,
                mime_type: v.mime_type,
                declared_length: v.declared_length,
                historical_sha256: v.historical_sha256.map(Bytes::take),
                width: v.width,
                height: v.height,
                original: v.original.map(RepresentationJson::value),
                preview: v.preview.map(RepresentationJson::value),
            })
            .collect(),
    };
    value
        .validate(limits.protocol()?)
        .map_err(|_| Error::Rejected)?;
    Ok(value)
}

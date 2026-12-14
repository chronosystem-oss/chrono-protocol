// Created by Kimiharu Miyakoshi on 2026/12/12.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: MIT
//! Compact self-describing binary serde format for single stored entity values.
//!
//! A value is `MAGIC` followed by exactly one tagged value. The data model mirrors
//! serde_json (struct = map keyed by field name, unit variant = string, other
//! variants = one-entry map, `None`/unit = null), so every type that round-trips
//! through serde_json round-trips here. Values without `MAGIC` are legacy JSON.
//!
//! Tags: 0x00 unit/none, 0x01 false, 0x02 true, 0x03 unsigned LEB128, 0x04 zigzag
//! LEB128 (negatives only), 0x05 f64 LE, 0x06 bytes, 0x07 string, 0x08 seq,
//! 0x09 map, 0x0A packed seq of u8.
use serde::de::{self, IntoDeserializer as _};
use serde::ser::{self, Impossible};
use zeroize::Zeroize as _;

pub(crate) const MAGIC: [u8; 2] = [0xB5, 0x01];

const TAG_UNIT: u8 = 0x00;
const TAG_FALSE: u8 = 0x01;
const TAG_TRUE: u8 = 0x02;
const TAG_UINT: u8 = 0x03;
const TAG_SINT: u8 = 0x04;
const TAG_F64: u8 = 0x05;
const TAG_BYTES: u8 = 0x06;
const TAG_STR: u8 = 0x07;
const TAG_SEQ: u8 = 0x08;
const TAG_MAP: u8 = 0x09;
const TAG_PACKED: u8 = 0x0A;

/// Maximum nesting of seq / map / enum-with-content / `Some`.
const MAX_DEPTH: usize = 128;

/// Errors never carry bytes or text taken from the value being coded: serde's
/// free-form messages (which may quote data) are dropped on purpose.
#[derive(Debug, thiserror::Error)]
pub(crate) enum CodecError {
    #[error("binary value is truncated")]
    Truncated,
    #[error("trailing bytes after the binary value")]
    TrailingBytes,
    #[error("unknown tag in binary value")]
    InvalidTag,
    #[error("invalid LEB128 integer (over-long, overflowing or non-minimal)")]
    InvalidVarint,
    #[error("length or count exceeds the remaining input")]
    LengthExceedsInput,
    #[error("string is not valid UTF-8")]
    InvalidUtf8,
    #[error("nesting deeper than {MAX_DEPTH}")]
    DepthExceeded,
    #[error("enum must be a string or a map with exactly one entry")]
    InvalidEnum,
    #[error("sequence or map has more entries than the type consumes")]
    TrailingElements,
    #[error("serialized element count differs from the declared length")]
    CountMismatch,
    #[error("encoded length differs between the counting and writing passes")]
    LengthMismatch,
    #[error("invalid type: {unexpected}, expected {expected}")]
    InvalidType {
        unexpected: &'static str,
        expected: String,
    },
    #[error("invalid value: {unexpected}, expected {expected}")]
    InvalidValue {
        unexpected: &'static str,
        expected: String,
    },
    #[error("invalid length {len}, expected {expected}")]
    InvalidLength { len: usize, expected: String },
    #[error("unknown enum variant")]
    UnknownVariant,
    #[error("unknown field")]
    UnknownField,
    #[error("missing field `{0}`")]
    MissingField(&'static str),
    #[error("duplicate field `{0}`")]
    DuplicateField(&'static str),
    #[error("value rejected by its serde implementation")]
    Custom,
    #[error("legacy JSON value is invalid ({0:?})")]
    LegacyJson(serde_json::error::Category),
}

type Result<T> = std::result::Result<T, CodecError>;

fn unexpected_kind(unexpected: &de::Unexpected<'_>) -> &'static str {
    match unexpected {
        de::Unexpected::Bool(_) => "boolean",
        de::Unexpected::Unsigned(_) | de::Unexpected::Signed(_) => "integer",
        de::Unexpected::Float(_) => "float",
        de::Unexpected::Char(_) => "character",
        de::Unexpected::Str(_) => "string",
        de::Unexpected::Bytes(_) => "byte array",
        de::Unexpected::Unit => "unit",
        de::Unexpected::Option => "option",
        de::Unexpected::NewtypeStruct => "newtype struct",
        de::Unexpected::Seq => "sequence",
        de::Unexpected::Map => "map",
        de::Unexpected::Enum => "enum",
        de::Unexpected::UnitVariant => "unit variant",
        de::Unexpected::NewtypeVariant => "newtype variant",
        de::Unexpected::TupleVariant => "tuple variant",
        de::Unexpected::StructVariant => "struct variant",
        de::Unexpected::Other(_) => "other value",
    }
}

impl ser::Error for CodecError {
    fn custom<T: std::fmt::Display>(_msg: T) -> Self {
        CodecError::Custom
    }
}

impl de::Error for CodecError {
    fn custom<T: std::fmt::Display>(_msg: T) -> Self {
        CodecError::Custom
    }
    fn invalid_type(unexp: de::Unexpected<'_>, exp: &dyn de::Expected) -> Self {
        CodecError::InvalidType {
            unexpected: unexpected_kind(&unexp),
            expected: exp.to_string(),
        }
    }
    fn invalid_value(unexp: de::Unexpected<'_>, exp: &dyn de::Expected) -> Self {
        CodecError::InvalidValue {
            unexpected: unexpected_kind(&unexp),
            expected: exp.to_string(),
        }
    }
    fn invalid_length(len: usize, exp: &dyn de::Expected) -> Self {
        CodecError::InvalidLength {
            len,
            expected: exp.to_string(),
        }
    }
    fn unknown_variant(_variant: &str, _expected: &'static [&'static str]) -> Self {
        CodecError::UnknownVariant
    }
    fn unknown_field(_field: &str, _expected: &'static [&'static str]) -> Self {
        CodecError::UnknownField
    }
    fn missing_field(field: &'static str) -> Self {
        CodecError::MissingField(field)
    }
    fn duplicate_field(field: &'static str) -> Self {
        CodecError::DuplicateField(field)
    }
}

/// True when `bytes` is a binary value (starts with `MAGIC`) rather than legacy JSON.
#[cfg(test)]
pub(crate) fn is_binary(bytes: &[u8]) -> bool {
    bytes.starts_with(&MAGIC)
}

/// Serializes `value` as MAGIC + one binary value in one pass. The buffer grows by
/// copying into a larger allocation and wiping the old one, and the result is
/// returned in an allocation of its exact length, so no freed allocation keeps a
/// copy of secret bytes.
pub(crate) fn encode<T: serde::Serialize + ?Sized>(value: &T) -> Result<Vec<u8>> {
    let mut sink = Fixed {
        buf: Vec::with_capacity(INITIAL_CAPACITY),
    };
    let written = sink.put(&MAGIC).and_then(|()| {
        value.serialize(&mut Ser {
            out: &mut sink,
            depth: 0,
        })
    });
    let mut buf = sink.buf;
    if let Err(error) = written {
        wipe_buffer(&mut buf);
        return Err(error);
    }
    if buf.capacity() != buf.len() {
        // Return an allocation of the exact length; wipe the larger one.
        let mut exact = Vec::with_capacity(buf.len());
        exact.extend_from_slice(&buf);
        wipe_buffer(&mut buf);
        buf = exact;
    }
    Ok(buf)
}

// Preserve Vec::zeroize's full-capacity wipe before releasing scratch space.
fn wipe_buffer(bytes: &mut Vec<u8>) {
    super::shared_value::wipe_bytes(bytes);
    bytes.spare_capacity_mut().zeroize();
    bytes.clear();
}

/// First allocation of a write; larger values grow by doubling (see `Fixed::reserve`).
const INITIAL_CAPACITY: usize = 256;

/// Exact encoded length (including MAGIC) computed without storing any byte.
#[cfg(test)]
fn counted_len<T: serde::Serialize + ?Sized>(value: &T) -> Result<usize> {
    let mut counter = Counter { len: 0 };
    counter.put(&MAGIC)?;
    value.serialize(&mut Ser {
        out: &mut counter,
        depth: 0,
    })?;
    Ok(counter.len)
}

/// If `bytes` starts with MAGIC, decode the binary value (must consume all input);
/// otherwise decode with `serde_json::from_slice` (legacy values).
pub(crate) fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    match bytes.strip_prefix(&MAGIC) {
        Some(body) => {
            let mut de = De {
                input: body,
                depth: 0,
            };
            let value = T::deserialize(&mut de)?;
            if de.input.is_empty() {
                Ok(value)
            } else {
                Err(CodecError::TrailingBytes)
            }
        }
        None => serde_json::from_slice(bytes).map_err(|e| CodecError::LegacyJson(e.classify())),
    }
}

// ---------------------------------------------------------------------------
// LEB128
// ---------------------------------------------------------------------------

struct Leb {
    buf: [u8; 10],
    len: usize,
}

impl Leb {
    fn new(mut value: u64) -> Self {
        let mut buf = [0u8; 10];
        let mut len = 0;
        for slot in &mut buf {
            let low = (value & 0x7F) as u8;
            value >>= 7;
            len += 1;
            if value == 0 {
                *slot = low;
                break;
            }
            *slot = low | 0x80;
        }
        Leb { buf, len }
    }

    fn as_slice(&self) -> &[u8] {
        self.buf.get(..self.len).unwrap_or(&self.buf)
    }
}

fn zigzag(value: i64) -> u64 {
    ((value << 1) ^ (value >> 63)) as u64
}

fn unzigzag(value: u64) -> i64 {
    ((value >> 1) as i64) ^ -((value & 1) as i64)
}

// ---------------------------------------------------------------------------
// Sinks: the serializer writes into `Fixed`; tests also drive a counting pass
// (`Counter`) to check the written length.
// ---------------------------------------------------------------------------

#[cfg_attr(not(test), allow(dead_code))]
trait Sink {
    fn put(&mut self, bytes: &[u8]) -> Result<()>;
    /// One byte (tags and packed u8 runs); sinks may override with a faster path.
    #[inline]
    fn put_byte(&mut self, byte: u8) -> Result<()> {
        self.put(&[byte])
    }
    fn pos(&self) -> usize;
    /// Overwrites the tag byte written at `pos`.
    fn set_tag(&mut self, pos: usize, tag: u8) -> Result<()>;
    /// Inserts `bytes` at `pos`, shifting the tail (no reallocation).
    fn insert(&mut self, pos: usize, bytes: &[u8]) -> Result<()>;
    /// Rewrites the raw u8 run `start..` as individually tagged unsigned integers.
    /// `big` is the number of bytes >= 0x80 in that run (two-byte LEB128).
    fn unpack(&mut self, start: usize, big: usize) -> Result<()>;
}

#[cfg(test)]
struct Counter {
    len: usize,
}

#[cfg(test)]
impl Counter {
    fn add(&mut self, n: usize) -> Result<()> {
        self.len = self.len.checked_add(n).ok_or(CodecError::LengthMismatch)?;
        Ok(())
    }
}

#[cfg(test)]
impl Sink for Counter {
    fn put(&mut self, bytes: &[u8]) -> Result<()> {
        self.add(bytes.len())
    }
    fn pos(&self) -> usize {
        self.len
    }
    fn set_tag(&mut self, _pos: usize, _tag: u8) -> Result<()> {
        Ok(())
    }
    fn insert(&mut self, _pos: usize, bytes: &[u8]) -> Result<()> {
        self.add(bytes.len())
    }
    fn unpack(&mut self, start: usize, big: usize) -> Result<()> {
        let run = self
            .len
            .checked_sub(start)
            .ok_or(CodecError::LengthMismatch)?;
        self.add(run)?;
        self.add(big)
    }
}

/// Writes into a buffer that grows by copying into a larger allocation and wiping
/// the old one, so no freed allocation keeps a copy of secret bytes.
struct Fixed {
    buf: Vec<u8>,
}

impl Fixed {
    /// Makes room for `extra` more bytes without a reallocation inside `Vec`.
    #[inline]
    fn reserve(&mut self, extra: usize) -> Result<()> {
        let need = self
            .buf
            .len()
            .checked_add(extra)
            .ok_or(CodecError::LengthMismatch)?;
        if need <= self.buf.capacity() {
            return Ok(());
        }
        let grown = need.max(self.buf.capacity().saturating_mul(2));
        let mut next = Vec::with_capacity(grown);
        next.extend_from_slice(&self.buf);
        let mut old = std::mem::replace(&mut self.buf, next);
        wipe_buffer(&mut old);
        Ok(())
    }
}

impl Sink for Fixed {
    #[inline]
    fn put(&mut self, bytes: &[u8]) -> Result<()> {
        self.reserve(bytes.len())?;
        self.buf.extend_from_slice(bytes);
        Ok(())
    }
    #[inline]
    fn put_byte(&mut self, byte: u8) -> Result<()> {
        if self.buf.len() == self.buf.capacity() {
            self.reserve(1)?;
        }
        // Capacity was checked or reserved above: no reallocation inside `Vec`.
        self.buf.push(byte);
        Ok(())
    }
    fn pos(&self) -> usize {
        self.buf.len()
    }
    fn set_tag(&mut self, pos: usize, tag: u8) -> Result<()> {
        let slot = self.buf.get_mut(pos).ok_or(CodecError::LengthMismatch)?;
        *slot = tag;
        Ok(())
    }
    fn insert(&mut self, pos: usize, bytes: &[u8]) -> Result<()> {
        let old = self.buf.len();
        let end = old
            .checked_add(bytes.len())
            .ok_or(CodecError::LengthMismatch)?;
        let hole_end = pos
            .checked_add(bytes.len())
            .ok_or(CodecError::LengthMismatch)?;
        if pos > old {
            return Err(CodecError::LengthMismatch);
        }
        self.reserve(bytes.len())?;
        // Within the reserved capacity: no reallocation inside `Vec`.
        self.buf.resize(end, 0);
        self.buf.copy_within(pos..old, hole_end);
        self.buf
            .get_mut(pos..hole_end)
            .ok_or(CodecError::LengthMismatch)?
            .copy_from_slice(bytes);
        Ok(())
    }
    fn unpack(&mut self, start: usize, _big: usize) -> Result<()> {
        let mut run = self
            .buf
            .get(start..)
            .ok_or(CodecError::LengthMismatch)?
            .to_vec();
        self.buf.truncate(start);
        let mut result = Ok(());
        for &byte in &run {
            result = self
                .put(&[TAG_UINT])
                .and_then(|()| self.put(Leb::new(u64::from(byte)).as_slice()));
            if result.is_err() {
                break;
            }
        }
        run.zeroize();
        result
    }
}

// ---------------------------------------------------------------------------
// Serializer
// ---------------------------------------------------------------------------

struct Ser<'w, W: Sink> {
    out: &'w mut W,
    depth: usize,
}

impl<'w, W: Sink> Ser<'w, W> {
    fn enter(&mut self) -> Result<()> {
        if self.depth >= MAX_DEPTH {
            return Err(CodecError::DepthExceeded);
        }
        self.depth += 1;
        Ok(())
    }

    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn varint(&mut self, value: u64) -> Result<()> {
        self.out.put(Leb::new(value).as_slice())
    }

    fn uint(&mut self, value: u64) -> Result<()> {
        self.out.put_byte(TAG_UINT)?;
        self.varint(value)
    }

    fn int(&mut self, value: i64) -> Result<()> {
        match u64::try_from(value) {
            Ok(unsigned) => self.uint(unsigned),
            Err(_) => {
                self.out.put_byte(TAG_SINT)?;
                self.varint(zigzag(value))
            }
        }
    }

    fn blob(&mut self, tag: u8, bytes: &[u8]) -> Result<()> {
        self.out.put(&[tag])?;
        self.varint(bytes.len() as u64)?;
        self.out.put(bytes)
    }

    /// `{variant: ...}` header: a one-entry map whose key is the variant name.
    fn variant_header(&mut self, variant: &str) -> Result<()> {
        self.enter()?;
        self.out.put(&[TAG_MAP, 1])?;
        self.blob(TAG_STR, variant.as_bytes())
    }

    fn begin<'a>(
        &'a mut self,
        tag: u8,
        len: Option<usize>,
        levels: usize,
    ) -> Result<Compound<'a, 'w, W>> {
        self.enter()?;
        let tag_pos = self.out.pos();
        self.out.put(&[tag])?;
        let declared = match len {
            Some(len) => {
                let len = len as u64;
                self.varint(len)?;
                Some(len)
            }
            None => None,
        };
        let data_start = self.out.pos();
        Ok(Compound {
            ser: self,
            tag_pos,
            data_start,
            declared,
            count: 0,
            packed: tag == TAG_PACKED,
            big: 0,
            levels,
        })
    }
}

/// State of one seq / map being written. A seq starts as a packed u8 run and is
/// rewritten to the general form at the first element that is not a `u8`.
struct Compound<'a, 'w, W: Sink> {
    ser: &'a mut Ser<'w, W>,
    tag_pos: usize,
    data_start: usize,
    declared: Option<u64>,
    count: u64,
    packed: bool,
    big: usize,
    /// Depth levels to release at the end (2 for tuple / struct variants).
    levels: usize,
}

impl<W: Sink> Compound<'_, '_, W> {
    #[inline]
    fn element<T: serde::Serialize + ?Sized>(&mut self, value: &T) -> Result<()> {
        if self.packed {
            if let Ok(byte) = value.serialize(U8Probe) {
                self.ser.out.put_byte(byte)?;
                self.count = self.count.saturating_add(1);
                if byte >= 0x80 {
                    self.big = self.big.saturating_add(1);
                }
                return Ok(());
            }
            self.packed = false;
            self.ser.out.set_tag(self.tag_pos, TAG_SEQ)?;
            self.ser.out.unpack(self.data_start, self.big)?;
        }
        self.count = self.count.saturating_add(1);
        value.serialize(&mut *self.ser)
    }

    fn key<T: serde::Serialize + ?Sized>(&mut self, key: &T) -> Result<()> {
        self.count = self.count.saturating_add(1);
        key.serialize(&mut *self.ser)
    }

    fn value<T: serde::Serialize + ?Sized>(&mut self, value: &T) -> Result<()> {
        value.serialize(&mut *self.ser)
    }

    fn field<T: serde::Serialize + ?Sized>(&mut self, name: &'static str, value: &T) -> Result<()> {
        self.count = self.count.saturating_add(1);
        self.ser.blob(TAG_STR, name.as_bytes())?;
        value.serialize(&mut *self.ser)
    }

    fn finish(self) -> Result<()> {
        match self.declared {
            Some(declared) => {
                if declared != self.count {
                    return Err(CodecError::CountMismatch);
                }
            }
            None => {
                let header = self
                    .tag_pos
                    .checked_add(1)
                    .ok_or(CodecError::LengthMismatch)?;
                self.ser
                    .out
                    .insert(header, Leb::new(self.count).as_slice())?;
            }
        }
        for _ in 0..self.levels {
            self.ser.leave();
        }
        Ok(())
    }
}

impl<'a, 'w, W: Sink> ser::Serializer for &'a mut Ser<'w, W> {
    type Ok = ();
    type Error = CodecError;
    type SerializeSeq = Compound<'a, 'w, W>;
    type SerializeTuple = Compound<'a, 'w, W>;
    type SerializeTupleStruct = Compound<'a, 'w, W>;
    type SerializeTupleVariant = Compound<'a, 'w, W>;
    type SerializeMap = Compound<'a, 'w, W>;
    type SerializeStruct = Compound<'a, 'w, W>;
    type SerializeStructVariant = Compound<'a, 'w, W>;

    fn serialize_bool(self, v: bool) -> Result<()> {
        self.out.put(&[if v { TAG_TRUE } else { TAG_FALSE }])
    }
    fn serialize_i8(self, v: i8) -> Result<()> {
        self.int(i64::from(v))
    }
    fn serialize_i16(self, v: i16) -> Result<()> {
        self.int(i64::from(v))
    }
    fn serialize_i32(self, v: i32) -> Result<()> {
        self.int(i64::from(v))
    }
    fn serialize_i64(self, v: i64) -> Result<()> {
        self.int(v)
    }
    fn serialize_u8(self, v: u8) -> Result<()> {
        self.uint(u64::from(v))
    }
    fn serialize_u16(self, v: u16) -> Result<()> {
        self.uint(u64::from(v))
    }
    fn serialize_u32(self, v: u32) -> Result<()> {
        self.uint(u64::from(v))
    }
    fn serialize_u64(self, v: u64) -> Result<()> {
        self.uint(v)
    }
    fn serialize_f32(self, v: f32) -> Result<()> {
        self.serialize_f64(f64::from(v))
    }
    fn serialize_f64(self, v: f64) -> Result<()> {
        self.out.put(&[TAG_F64])?;
        self.out.put(&v.to_le_bytes())
    }
    fn serialize_char(self, v: char) -> Result<()> {
        let mut buf = [0u8; 4];
        self.blob(TAG_STR, v.encode_utf8(&mut buf).as_bytes())
    }
    fn serialize_str(self, v: &str) -> Result<()> {
        self.blob(TAG_STR, v.as_bytes())
    }
    fn serialize_bytes(self, v: &[u8]) -> Result<()> {
        self.blob(TAG_BYTES, v)
    }
    fn serialize_none(self) -> Result<()> {
        self.out.put_byte(TAG_UNIT)
    }
    fn serialize_some<T: serde::Serialize + ?Sized>(self, value: &T) -> Result<()> {
        self.enter()?;
        value.serialize(&mut *self)?;
        self.leave();
        Ok(())
    }
    fn serialize_unit(self) -> Result<()> {
        self.out.put_byte(TAG_UNIT)
    }
    fn serialize_unit_struct(self, _name: &'static str) -> Result<()> {
        self.out.put_byte(TAG_UNIT)
    }
    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
    ) -> Result<()> {
        self.blob(TAG_STR, variant.as_bytes())
    }
    fn serialize_newtype_struct<T: serde::Serialize + ?Sized>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<()> {
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: serde::Serialize + ?Sized>(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<()> {
        self.variant_header(variant)?;
        value.serialize(&mut *self)?;
        self.leave();
        Ok(())
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq> {
        self.begin(TAG_PACKED, len, 1)
    }
    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple> {
        self.begin(TAG_PACKED, Some(len), 1)
    }
    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct> {
        self.begin(TAG_PACKED, Some(len), 1)
    }
    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant> {
        self.variant_header(variant)?;
        self.begin(TAG_PACKED, Some(len), 2)
    }
    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap> {
        self.begin(TAG_MAP, len, 1)
    }
    fn serialize_struct(self, _name: &'static str, len: usize) -> Result<Self::SerializeStruct> {
        self.begin(TAG_MAP, Some(len), 1)
    }
    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant> {
        self.variant_header(variant)?;
        self.begin(TAG_MAP, Some(len), 2)
    }
    // Same answer as serde_json, and the same answer serde's buffered `Content`
    // deserializer (untagged / flatten) gives, so a type that branches on this
    // takes one consistent path on write and on read.
    fn is_human_readable(&self) -> bool {
        true
    }
}

impl<W: Sink> ser::SerializeSeq for Compound<'_, '_, W> {
    type Ok = ();
    type Error = CodecError;
    fn serialize_element<T: serde::Serialize + ?Sized>(&mut self, value: &T) -> Result<()> {
        self.element(value)
    }
    fn end(self) -> Result<()> {
        self.finish()
    }
}

impl<W: Sink> ser::SerializeTuple for Compound<'_, '_, W> {
    type Ok = ();
    type Error = CodecError;
    fn serialize_element<T: serde::Serialize + ?Sized>(&mut self, value: &T) -> Result<()> {
        self.element(value)
    }
    fn end(self) -> Result<()> {
        self.finish()
    }
}

impl<W: Sink> ser::SerializeTupleStruct for Compound<'_, '_, W> {
    type Ok = ();
    type Error = CodecError;
    fn serialize_field<T: serde::Serialize + ?Sized>(&mut self, value: &T) -> Result<()> {
        self.element(value)
    }
    fn end(self) -> Result<()> {
        self.finish()
    }
}

impl<W: Sink> ser::SerializeTupleVariant for Compound<'_, '_, W> {
    type Ok = ();
    type Error = CodecError;
    fn serialize_field<T: serde::Serialize + ?Sized>(&mut self, value: &T) -> Result<()> {
        self.element(value)
    }
    fn end(self) -> Result<()> {
        self.finish()
    }
}

impl<W: Sink> ser::SerializeMap for Compound<'_, '_, W> {
    type Ok = ();
    type Error = CodecError;
    fn serialize_key<T: serde::Serialize + ?Sized>(&mut self, key: &T) -> Result<()> {
        self.key(key)
    }
    fn serialize_value<T: serde::Serialize + ?Sized>(&mut self, value: &T) -> Result<()> {
        self.value(value)
    }
    fn end(self) -> Result<()> {
        self.finish()
    }
}

impl<W: Sink> ser::SerializeStruct for Compound<'_, '_, W> {
    type Ok = ();
    type Error = CodecError;
    fn serialize_field<T: serde::Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<()> {
        self.field(key, value)
    }
    fn end(self) -> Result<()> {
        self.finish()
    }
}

impl<W: Sink> ser::SerializeStructVariant for Compound<'_, '_, W> {
    type Ok = ();
    type Error = CodecError;
    fn serialize_field<T: serde::Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<()> {
        self.field(key, value)
    }
    fn end(self) -> Result<()> {
        self.finish()
    }
}

// ---------------------------------------------------------------------------
// Probe: answers "is this element serialized with serialize_u8?" without output.
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct ProbeMiss;

impl std::fmt::Display for ProbeMiss {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("element is not a u8")
    }
}

impl std::error::Error for ProbeMiss {}

impl ser::Error for ProbeMiss {
    fn custom<T: std::fmt::Display>(_msg: T) -> Self {
        ProbeMiss
    }
}

struct U8Probe;

type Miss<T> = std::result::Result<T, ProbeMiss>;

macro_rules! probe_miss {
    ($($method:ident($ty:ty))*) => {
        $(fn $method(self, _v: $ty) -> Miss<u8> {
            Err(ProbeMiss)
        })*
    };
}

impl ser::Serializer for U8Probe {
    type Ok = u8;
    type Error = ProbeMiss;
    type SerializeSeq = Impossible<u8, ProbeMiss>;
    type SerializeTuple = Impossible<u8, ProbeMiss>;
    type SerializeTupleStruct = Impossible<u8, ProbeMiss>;
    type SerializeTupleVariant = Impossible<u8, ProbeMiss>;
    type SerializeMap = Impossible<u8, ProbeMiss>;
    type SerializeStruct = Impossible<u8, ProbeMiss>;
    type SerializeStructVariant = Impossible<u8, ProbeMiss>;

    fn serialize_u8(self, v: u8) -> Miss<u8> {
        Ok(v)
    }
    // A newtype struct is its content, exactly as in the real serializer.
    fn serialize_newtype_struct<T: serde::Serialize + ?Sized>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Miss<u8> {
        value.serialize(self)
    }

    probe_miss! {
        serialize_bool(bool) serialize_i8(i8) serialize_i16(i16) serialize_i32(i32)
        serialize_i64(i64) serialize_u16(u16) serialize_u32(u32) serialize_u64(u64)
        serialize_f32(f32) serialize_f64(f64) serialize_char(char) serialize_str(&str)
        serialize_bytes(&[u8]) serialize_unit_struct(&'static str)
    }

    fn serialize_none(self) -> Miss<u8> {
        Err(ProbeMiss)
    }
    fn serialize_some<T: serde::Serialize + ?Sized>(self, _value: &T) -> Miss<u8> {
        Err(ProbeMiss)
    }
    fn serialize_unit(self) -> Miss<u8> {
        Err(ProbeMiss)
    }
    fn serialize_unit_variant(self, _n: &'static str, _i: u32, _v: &'static str) -> Miss<u8> {
        Err(ProbeMiss)
    }
    fn serialize_newtype_variant<T: serde::Serialize + ?Sized>(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _value: &T,
    ) -> Miss<u8> {
        Err(ProbeMiss)
    }
    fn serialize_seq(self, _len: Option<usize>) -> Miss<Self::SerializeSeq> {
        Err(ProbeMiss)
    }
    fn serialize_tuple(self, _len: usize) -> Miss<Self::SerializeTuple> {
        Err(ProbeMiss)
    }
    fn serialize_tuple_struct(
        self,
        _n: &'static str,
        _len: usize,
    ) -> Miss<Self::SerializeTupleStruct> {
        Err(ProbeMiss)
    }
    fn serialize_tuple_variant(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _len: usize,
    ) -> Miss<Self::SerializeTupleVariant> {
        Err(ProbeMiss)
    }
    fn serialize_map(self, _len: Option<usize>) -> Miss<Self::SerializeMap> {
        Err(ProbeMiss)
    }
    fn serialize_struct(self, _n: &'static str, _len: usize) -> Miss<Self::SerializeStruct> {
        Err(ProbeMiss)
    }
    fn serialize_struct_variant(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _len: usize,
    ) -> Miss<Self::SerializeStructVariant> {
        Err(ProbeMiss)
    }
    fn is_human_readable(&self) -> bool {
        true
    }
}

// ---------------------------------------------------------------------------
// Deserializer
// ---------------------------------------------------------------------------

struct De<'de> {
    input: &'de [u8],
    depth: usize,
}

impl<'de> De<'de> {
    fn enter(&mut self) -> Result<()> {
        if self.depth >= MAX_DEPTH {
            return Err(CodecError::DepthExceeded);
        }
        self.depth += 1;
        Ok(())
    }

    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn peek(&self) -> Result<u8> {
        self.input.first().copied().ok_or(CodecError::Truncated)
    }

    fn byte(&mut self) -> Result<u8> {
        let (&first, rest) = self.input.split_first().ok_or(CodecError::Truncated)?;
        self.input = rest;
        Ok(first)
    }

    fn take(&mut self, len: usize) -> Result<&'de [u8]> {
        let (head, rest) = self
            .input
            .split_at_checked(len)
            .ok_or(CodecError::Truncated)?;
        self.input = rest;
        Ok(head)
    }

    /// A 0x04 integer: written only for negative values, so a non-negative one is rejected.
    fn negative(&mut self) -> Result<i64> {
        let value = unzigzag(self.varint()?);
        if value >= 0 {
            return Err(CodecError::InvalidVarint);
        }
        Ok(value)
    }

    fn varint(&mut self) -> Result<u64> {
        let mut value = 0u64;
        for index in 0..10u32 {
            let byte = self.byte()?;
            let low = u64::from(byte & 0x7F);
            // The tenth byte holds bit 63 only.
            if index == 9 && low > 1 {
                return Err(CodecError::InvalidVarint);
            }
            value |= low << (7 * index);
            if byte & 0x80 == 0 {
                // A final zero byte after the first is a non-minimal encoding.
                if byte == 0 && index > 0 {
                    return Err(CodecError::InvalidVarint);
                }
                return Ok(value);
            }
        }
        Err(CodecError::InvalidVarint)
    }

    /// Reads a length / count and checks it against the remaining input, where
    /// every counted item needs at least `min_bytes` bytes.
    fn count(&mut self, min_bytes: usize) -> Result<usize> {
        let count = usize::try_from(self.varint()?).map_err(|_| CodecError::LengthExceedsInput)?;
        let needed = count
            .checked_mul(min_bytes)
            .ok_or(CodecError::LengthExceedsInput)?;
        if needed > self.input.len() {
            return Err(CodecError::LengthExceedsInput);
        }
        Ok(count)
    }

    fn blob(&mut self) -> Result<&'de [u8]> {
        let len = self.count(1)?;
        self.take(len)
    }

    fn string(&mut self) -> Result<&'de str> {
        std::str::from_utf8(self.blob()?).map_err(|_| CodecError::InvalidUtf8)
    }

    fn float(&mut self) -> Result<f64> {
        let raw: [u8; 8] = self
            .take(8)?
            .try_into()
            .map_err(|_| CodecError::Truncated)?;
        Ok(f64::from_le_bytes(raw))
    }

    /// Body of a 0x08 seq (tag already consumed).
    fn seq<V: de::Visitor<'de>>(&mut self, visitor: V) -> Result<V::Value> {
        let left = self.count(1)?;
        self.enter()?;
        let mut access = Elements { de: self, left };
        let value = visitor.visit_seq(&mut access)?;
        if access.left != 0 {
            return Err(CodecError::TrailingElements);
        }
        self.leave();
        Ok(value)
    }

    /// Body of a 0x09 map (tag already consumed).
    fn map<V: de::Visitor<'de>>(&mut self, visitor: V) -> Result<V::Value> {
        let left = self.count(2)?;
        self.enter()?;
        let mut access = Elements { de: self, left };
        let value = visitor.visit_map(&mut access)?;
        if access.left != 0 {
            return Err(CodecError::TrailingElements);
        }
        self.leave();
        Ok(value)
    }

    /// One whole value, dispatched on its tag.
    fn any<V: de::Visitor<'de>>(&mut self, visitor: V) -> Result<V::Value> {
        match self.byte()? {
            TAG_UNIT => visitor.visit_unit(),
            TAG_FALSE => visitor.visit_bool(false),
            TAG_TRUE => visitor.visit_bool(true),
            TAG_UINT => visitor.visit_u64(self.varint()?),
            TAG_SINT => visitor.visit_i64(self.negative()?),
            TAG_F64 => visitor.visit_f64(self.float()?),
            TAG_BYTES => visitor.visit_borrowed_bytes(self.blob()?),
            TAG_STR => visitor.visit_borrowed_str(self.string()?),
            TAG_SEQ => self.seq(visitor),
            TAG_MAP => self.map(visitor),
            // Like the JSON array it replaces: a seq of u8 (serde's buffered
            // `Content` cannot turn bytes back into a `Vec<u8>` seq).
            TAG_PACKED => packed_seq(self.blob()?, visitor),
            _ => Err(CodecError::InvalidTag),
        }
    }

    /// Skips one whole value, validating its structure.
    fn skip(&mut self) -> Result<()> {
        match self.byte()? {
            TAG_UNIT | TAG_FALSE | TAG_TRUE => Ok(()),
            TAG_UINT => self.varint().map(|_| ()),
            TAG_SINT => self.negative().map(|_| ()),
            TAG_F64 => self.take(8).map(|_| ()),
            TAG_BYTES | TAG_PACKED => self.blob().map(|_| ()),
            TAG_STR => self.string().map(|_| ()),
            TAG_SEQ => {
                let count = self.count(1)?;
                self.skip_many(count)
            }
            TAG_MAP => {
                let count = self.count(2)?;
                self.skip_many(count)?;
                self.skip_many(count)
            }
            _ => Err(CodecError::InvalidTag),
        }
    }

    fn skip_many(&mut self, count: usize) -> Result<()> {
        self.enter()?;
        for _ in 0..count {
            self.skip()?;
        }
        self.leave();
        Ok(())
    }
}

fn packed_seq<'de, V: de::Visitor<'de>>(bytes: &'de [u8], visitor: V) -> Result<V::Value> {
    let mut access = U8Elements { bytes };
    let value = visitor.visit_seq(&mut access)?;
    if access.bytes.is_empty() {
        Ok(value)
    } else {
        Err(CodecError::TrailingElements)
    }
}

impl<'de> de::Deserializer<'de> for &mut De<'de> {
    type Error = CodecError;

    fn deserialize_any<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        self.any(visitor)
    }

    // Visitors of the primitive types check kind and range themselves.
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string unit unit_struct
        map struct
    }

    /// Field and variant names are strings only (as written), so a value has one
    /// encoding: no field or variant chosen by index or by a byte string.
    fn deserialize_identifier<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        match self.byte()? {
            TAG_STR => visitor.visit_borrowed_str(self.string()?),
            _ => Err(CodecError::InvalidTag),
        }
    }

    fn deserialize_bytes<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        if self.peek()? == TAG_PACKED {
            self.byte()?;
            return visitor.visit_borrowed_bytes(self.blob()?);
        }
        self.any(visitor)
    }

    fn deserialize_byte_buf<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        self.deserialize_bytes(visitor)
    }

    fn deserialize_option<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        if self.peek()? == TAG_UNIT {
            self.byte()?;
            return visitor.visit_none();
        }
        self.enter()?;
        let value = visitor.visit_some(&mut *self)?;
        self.leave();
        Ok(value)
    }

    fn deserialize_newtype_struct<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_seq<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        if self.peek()? == TAG_BYTES {
            self.byte()?;
            return packed_seq(self.blob()?, visitor);
        }
        self.any(visitor)
    }

    fn deserialize_tuple<V: de::Visitor<'de>>(self, _len: usize, visitor: V) -> Result<V::Value> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_enum<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value> {
        match self.byte()? {
            TAG_STR => visitor.visit_enum(self.string()?.into_deserializer()),
            TAG_MAP => {
                if self.varint()? != 1 {
                    return Err(CodecError::InvalidEnum);
                }
                self.enter()?;
                let value = visitor.visit_enum(Variant { de: &mut *self })?;
                self.leave();
                Ok(value)
            }
            _ => Err(CodecError::InvalidEnum),
        }
    }

    fn deserialize_ignored_any<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        self.skip()?;
        visitor.visit_unit()
    }

    fn is_human_readable(&self) -> bool {
        true
    }
}

/// Remaining elements of a seq, or remaining entries of a map.
struct Elements<'a, 'de> {
    de: &'a mut De<'de>,
    left: usize,
}

impl<'de> de::SeqAccess<'de> for Elements<'_, 'de> {
    type Error = CodecError;

    fn next_element_seed<T: de::DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>> {
        match self.left.checked_sub(1) {
            Some(left) => {
                self.left = left;
                seed.deserialize(&mut *self.de).map(Some)
            }
            None => Ok(None),
        }
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.left)
    }
}

impl<'de> de::MapAccess<'de> for Elements<'_, 'de> {
    type Error = CodecError;

    fn next_key_seed<K: de::DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>> {
        match self.left.checked_sub(1) {
            Some(left) => {
                self.left = left;
                seed.deserialize(&mut *self.de).map(Some)
            }
            None => Ok(None),
        }
    }

    fn next_value_seed<V: de::DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value> {
        seed.deserialize(&mut *self.de)
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.left)
    }
}

/// Elements of a packed u8 run: no tag parsing, one `visit_u8` per byte.
struct U8Elements<'de> {
    bytes: &'de [u8],
}

impl<'de> de::SeqAccess<'de> for U8Elements<'de> {
    type Error = CodecError;

    #[inline]
    fn next_element_seed<T: de::DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>> {
        match self.bytes.split_first() {
            Some((&byte, rest)) => {
                self.bytes = rest;
                seed.deserialize(U8De(byte)).map(Some)
            }
            None => Ok(None),
        }
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.bytes.len())
    }
}

struct U8De(u8);

impl<'de> de::Deserializer<'de> for U8De {
    type Error = CodecError;

    #[inline]
    fn deserialize_any<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_u8(self.0)
    }

    fn deserialize_option<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value> {
        Err(CodecError::InvalidEnum)
    }

    fn deserialize_ignored_any<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_unit()
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes byte_buf
        unit unit_struct seq tuple tuple_struct map struct identifier
    }

    fn is_human_readable(&self) -> bool {
        true
    }
}

/// The single `{variant: content}` entry of an enum map.
struct Variant<'a, 'de> {
    de: &'a mut De<'de>,
}

impl<'de> de::EnumAccess<'de> for Variant<'_, 'de> {
    type Error = CodecError;
    type Variant = Self;

    fn variant_seed<V: de::DeserializeSeed<'de>>(self, seed: V) -> Result<(V::Value, Self)> {
        let variant = seed.deserialize(&mut *self.de)?;
        Ok((variant, self))
    }
}

impl<'de> de::VariantAccess<'de> for Variant<'_, 'de> {
    type Error = CodecError;

    fn unit_variant(self) -> Result<()> {
        <() as serde::Deserialize>::deserialize(self.de)
    }

    fn newtype_variant_seed<T: de::DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value> {
        seed.deserialize(self.de)
    }

    fn tuple_variant<V: de::Visitor<'de>>(self, _len: usize, visitor: V) -> Result<V::Value> {
        de::Deserializer::deserialize_seq(self.de, visitor)
    }

    fn struct_variant<V: de::Visitor<'de>>(
        self,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value> {
        de::Deserializer::deserialize_any(self.de, visitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::DeserializeOwned;
    use serde::{Deserialize, Serialize};
    use std::collections::{BTreeMap, HashMap};
    use std::fmt::Debug;

    // ---- sample types -----------------------------------------------------

    #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
    struct Inner {
        id: u32,
        name: String,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Unit;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Wrapper(u64);

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Pair(u8, String);

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    enum Kind {
        Plain,
        Newtype(Vec<u8>),
        Tuple(u8, u8, i32),
        Struct { inner: Inner, flag: bool },
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Outer {
        secret: Vec<u8>,
        hash: [u8; 32],
        inner: Inner,
        maybe: Option<Inner>,
        none: Option<u8>,
        kinds: Vec<Kind>,
        unit: Unit,
        wrapped: Wrapper,
        pair: Pair,
        nested: Vec<Vec<u8>>,
        signed: i64,
        ratio: f64,
        letter: char,
    }

    fn outer() -> Outer {
        Outer {
            secret: (0..=255u8).collect(),
            hash: [0xAB; 32],
            inner: Inner {
                id: 7,
                name: "鍵 / clé".into(),
            },
            maybe: Some(Inner {
                id: u32::MAX,
                name: String::new(),
            }),
            none: None,
            kinds: vec![
                Kind::Plain,
                Kind::Newtype(vec![1, 2, 200]),
                Kind::Tuple(1, 255, -5),
                Kind::Struct {
                    inner: Inner {
                        id: 1,
                        name: "x".into(),
                    },
                    flag: true,
                },
            ],
            unit: Unit,
            wrapped: Wrapper(u64::MAX),
            pair: Pair(9, "nine".into()),
            nested: vec![vec![], vec![0], vec![255, 128, 127]],
            signed: i64::MIN,
            ratio: -0.5,
            letter: 'é',
        }
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    enum Tagged {
        MaxEpochs(usize),
        KeepAll,
    }

    /// Shape of OpenMLS `PastEpochDeletionPolicy`'s read format.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(untagged)]
    enum Format {
        Int(u64),
        Tagged(Tagged),
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(untagged)]
    enum UntaggedBlob {
        Blob { data: Vec<u8>, n: u32 },
        Empty { items: Vec<String> },
        Num(u64),
    }

    #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
    struct Lenient {
        a: u32,
        #[serde(default)]
        b: Vec<u8>,
        #[serde(skip)]
        c: u32,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct LenientOld {
        a: u32,
    }

    /// Mimics `tls_codec::VLByteVec`: `serialize_bytes` out, `deserialize_any`
    /// accepting a byte blob or a seq of u8 in.
    #[derive(Debug, Clone, PartialEq)]
    struct Blob(Vec<u8>);

    impl Serialize for Blob {
        fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
            s.serialize_bytes(&self.0)
        }
    }

    struct BlobVisitor;

    impl<'de> de::Visitor<'de> for BlobVisitor {
        type Value = Vec<u8>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("bytes or a seq of u8")
        }
        fn visit_bytes<E: de::Error>(self, v: &[u8]) -> std::result::Result<Vec<u8>, E> {
            Ok(v.to_vec())
        }
        fn visit_byte_buf<E: de::Error>(self, v: Vec<u8>) -> std::result::Result<Vec<u8>, E> {
            Ok(v)
        }
        fn visit_seq<A: de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> std::result::Result<Vec<u8>, A::Error> {
            let mut out = Vec::new();
            while let Some(byte) = seq.next_element::<u8>()? {
                out.push(byte);
            }
            Ok(out)
        }
    }

    impl<'de> Deserialize<'de> for Blob {
        fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
            d.deserialize_any(BlobVisitor).map(Blob)
        }
    }

    /// Plain `Vec<u8>` seq out, `deserialize_byte_buf` in (serde_bytes-like reader).
    #[derive(Debug, Clone, PartialEq)]
    struct ByteBufReader(Vec<u8>);

    impl Serialize for ByteBufReader {
        fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
            self.0.serialize(s)
        }
    }

    impl<'de> Deserialize<'de> for ByteBufReader {
        fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
            d.deserialize_byte_buf(BlobVisitor).map(ByteBufReader)
        }
    }

    /// Seq of unknown length (`serialize_seq(None)`), optionally followed by a string.
    struct UnknownLen<'a>(&'a [u16], Option<&'a str>);

    impl Serialize for UnknownLen<'_> {
        fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
            use serde::ser::SerializeSeq as _;
            let mut seq = s.serialize_seq(None)?;
            for &item in self.0 {
                match u8::try_from(item) {
                    Ok(byte) => seq.serialize_element(&byte)?,
                    Err(_) => seq.serialize_element(&item)?,
                }
            }
            if let Some(text) = self.1 {
                seq.serialize_element(text)?;
            }
            seq.end()
        }
    }

    struct UnknownLenMap<'a>(&'a [(u8, &'a str)]);

    impl Serialize for UnknownLenMap<'_> {
        fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
            use serde::ser::SerializeMap as _;
            let mut map = s.serialize_map(None)?;
            for (key, value) in self.0 {
                map.serialize_entry(key, value)?;
            }
            map.end()
        }
    }

    struct LyingLen;

    impl Serialize for LyingLen {
        fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
            use serde::ser::SerializeSeq as _;
            let mut seq = s.serialize_seq(Some(3))?;
            seq.serialize_element(&1u8)?;
            seq.end()
        }
    }

    /// Any value, read through `deserialize_any`.
    #[derive(Debug, Clone, PartialEq)]
    enum Value {
        Unit,
        Bool(bool),
        U(u64),
        I(i64),
        F(f64),
        Bytes(Vec<u8>),
        Str(String),
        Seq(Vec<Value>),
        Map(Vec<(Value, Value)>),
    }

    struct ValueVisitor;

    impl<'de> de::Visitor<'de> for ValueVisitor {
        type Value = Value;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("any value")
        }
        fn visit_unit<E: de::Error>(self) -> std::result::Result<Value, E> {
            Ok(Value::Unit)
        }
        fn visit_bool<E: de::Error>(self, v: bool) -> std::result::Result<Value, E> {
            Ok(Value::Bool(v))
        }
        fn visit_u64<E: de::Error>(self, v: u64) -> std::result::Result<Value, E> {
            Ok(Value::U(v))
        }
        fn visit_i64<E: de::Error>(self, v: i64) -> std::result::Result<Value, E> {
            Ok(Value::I(v))
        }
        fn visit_f64<E: de::Error>(self, v: f64) -> std::result::Result<Value, E> {
            Ok(Value::F(v))
        }
        fn visit_bytes<E: de::Error>(self, v: &[u8]) -> std::result::Result<Value, E> {
            Ok(Value::Bytes(v.to_vec()))
        }
        fn visit_str<E: de::Error>(self, v: &str) -> std::result::Result<Value, E> {
            Ok(Value::Str(v.to_owned()))
        }
        fn visit_seq<A: de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> std::result::Result<Value, A::Error> {
            let mut out = Vec::new();
            while let Some(item) = seq.next_element()? {
                out.push(item);
            }
            Ok(Value::Seq(out))
        }
        fn visit_map<A: de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Value, A::Error> {
            let mut out = Vec::new();
            while let Some(entry) = map.next_entry()? {
                out.push(entry);
            }
            Ok(Value::Map(out))
        }
    }

    impl<'de> Deserialize<'de> for Value {
        fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
            d.deserialize_any(ValueVisitor)
        }
    }

    // ---- helpers ----------------------------------------------------------

    /// Binary round trip + the counting pass agrees with the written length. Returns the encoding.
    fn rt_bin<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) -> Vec<u8> {
        let encoded = encode(value).unwrap();
        assert!(is_binary(&encoded));
        assert_eq!(counted_len(value).unwrap(), encoded.len());
        assert_eq!(encoded.capacity(), encoded.len());
        let back: T = decode(&encoded).unwrap();
        assert_eq!(&back, value);
        // The value is skippable and readable through deserialize_any.
        decode::<de::IgnoredAny>(&encoded).unwrap();
        decode::<Value>(&encoded).unwrap();
        encoded
    }

    /// `rt_bin` + legacy JSON bytes decode to the same value + the decoded value
    /// re-serializes to the same JSON as the original.
    fn rt<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) -> Vec<u8> {
        let encoded = rt_bin(value);
        let json = serde_json::to_vec(value).unwrap();
        assert!(!is_binary(&json));
        let legacy: T = decode(&json).unwrap();
        assert_eq!(&legacy, value);
        let back: T = decode(&encoded).unwrap();
        assert_eq!(serde_json::to_vec(&back).unwrap(), json);
        encoded
    }

    fn body(bytes: &[u8]) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend_from_slice(bytes);
        out
    }

    // ---- round trips ------------------------------------------------------

    #[test]
    fn primitives_round_trip() {
        rt(&true);
        rt(&false);
        for v in [0u64, 1, 127, 128, 255, 256, 16_383, 16_384, u64::MAX - 1, u64::MAX] {
            rt(&v);
        }
        for v in [0i64, 1, -1, 63, -64, 64, -65, 127, 128, i64::MAX, i64::MIN, i64::MIN + 1] {
            rt(&v);
        }
        for v in [0u8, 127, 128, 255] {
            rt(&v);
        }
        rt(&i8::MIN);
        rt(&i8::MAX);
        rt(&u16::MAX);
        rt(&i16::MIN);
        rt(&u32::MAX);
        rt(&i32::MIN);
        rt(&usize::MAX);
        rt(&isize::MIN);
        for v in [0.0f64, -0.5, 1.0e300, f64::MIN_POSITIVE, f64::MAX] {
            rt(&v);
        }
        rt(&1.5f32);
        rt(&'a');
        rt(&'鍵');
        rt(&());
        rt(&Unit);
        rt(&Wrapper(128));
        let nan: f64 = decode(&encode(&f64::NAN).unwrap()).unwrap();
        assert!(nan.is_nan());
    }

    #[test]
    fn integer_encodings_are_exact() {
        assert_eq!(encode(&0u64).unwrap(), body(&[TAG_UINT, 0]));
        assert_eq!(encode(&127u8).unwrap(), body(&[TAG_UINT, 0x7F]));
        assert_eq!(encode(&128u16).unwrap(), body(&[TAG_UINT, 0x80, 0x01]));
        let mut max = vec![TAG_UINT];
        max.extend_from_slice(&[0xFF; 9]);
        max.push(0x01);
        assert_eq!(encode(&u64::MAX).unwrap(), body(&max));
        // Non-negative signed values use the unsigned tag.
        assert_eq!(encode(&5i8).unwrap(), body(&[TAG_UINT, 5]));
        assert_eq!(encode(&i64::MAX).unwrap().get(2), Some(&TAG_UINT));
        assert_eq!(encode(&-1i64).unwrap(), body(&[TAG_SINT, 1]));
        assert_eq!(encode(&-2i32).unwrap(), body(&[TAG_SINT, 3]));
        let mut min = vec![TAG_SINT];
        min.extend_from_slice(&[0xFF; 9]);
        min.push(0x01);
        assert_eq!(encode(&i64::MIN).unwrap(), body(&min));
    }

    #[test]
    fn integers_are_range_checked_by_the_target_type() {
        assert!(decode::<u8>(&encode(&256u32).unwrap()).is_err());
        assert!(decode::<u32>(&encode(&-1i32).unwrap()).is_err());
        assert!(decode::<i8>(&encode(&128u8).unwrap()).is_err());
        assert!(decode::<i64>(&encode(&u64::MAX).unwrap()).is_err());
        assert_eq!(decode::<i64>(&encode(&7u8).unwrap()).unwrap(), 7);
        assert_eq!(decode::<f64>(&encode(&7u8).unwrap()).unwrap(), 7.0);
        assert_eq!(decode::<f64>(&encode(&-7i8).unwrap()).unwrap(), -7.0);
    }

    #[test]
    fn strings_round_trip() {
        rt(&String::new());
        rt(&"ascii".to_owned());
        rt(&"日本語 – ключ – 🔑".to_owned());
        rt(&"x".repeat(300));
    }

    #[test]
    fn byte_sequences_are_packed() {
        let bytes: Vec<u8> = (0..=255).collect();
        let encoded = rt(&bytes);
        let mut expected = vec![TAG_PACKED, 0x80, 0x02];
        expected.extend_from_slice(&bytes);
        assert_eq!(encoded, body(&expected));

        assert_eq!(rt(&Vec::<u8>::new()), body(&[TAG_PACKED, 0]));

        let array = [0x5Au8; 32];
        let encoded = rt(&array);
        assert_eq!(encoded.len(), 2 + 2 + 32);
        assert_eq!(encoded.get(2), Some(&TAG_PACKED));

        let nested = vec![vec![1u8, 2], vec![], vec![255]];
        let encoded = rt(&nested);
        assert_eq!(
            encoded,
            body(&[TAG_SEQ, 3, TAG_PACKED, 2, 1, 2, TAG_PACKED, 0, TAG_PACKED, 1, 255])
        );

        // Wrong fixed length is an error, not a silent truncation.
        assert!(decode::<[u8; 32]>(&encode(&[0u8; 33].to_vec()).unwrap()).is_err());
        assert!(decode::<[u8; 32]>(&encode(&[0u8; 31].to_vec()).unwrap()).is_err());
    }

    #[test]
    fn non_byte_sequences_use_the_general_form() {
        assert_eq!(
            rt(&vec![1u16, 300]),
            body(&[TAG_SEQ, 2, TAG_UINT, 1, TAG_UINT, 0xAC, 0x02])
        );
        // u8 elements first, then another type: the packed run is rewritten.
        assert_eq!(
            rt(&(1u8, 200u8, "s".to_owned())),
            body(&[TAG_SEQ, 3, TAG_UINT, 1, TAG_UINT, 0xC8, 0x01, TAG_STR, 1, b's'])
        );
        rt(&(1u8, 2u8, 3u8));
        rt(&(true, 2u8, -3i8, "four".to_owned(), [5u8; 3]));
        rt(&Pair(250, "p".into()));
        rt(&vec![Some(1u8), None, Some(255)]);
        rt(&vec![String::new(); 3]);
        rt(&Vec::<String>::new());
    }

    #[test]
    fn unknown_length_sequences_and_maps() {
        let encoded = encode(&UnknownLen(&[1, 2, 255], None)).unwrap();
        assert_eq!(encoded, body(&[TAG_PACKED, 3, 1, 2, 255]));
        assert_eq!(counted_len(&UnknownLen(&[1, 2, 255], None)).unwrap(), encoded.len());
        assert_eq!(decode::<Vec<u8>>(&encoded).unwrap(), vec![1, 2, 255]);

        let long: Vec<u16> = (0..300).map(|i| i % 256).collect();
        let encoded = encode(&UnknownLen(&long, None)).unwrap();
        assert_eq!(counted_len(&UnknownLen(&long, None)).unwrap(), encoded.len());
        assert_eq!(encoded.get(2..5), Some(&[TAG_PACKED, 0xAC, 0x02][..]));
        assert_eq!(decode::<Vec<u16>>(&encoded).unwrap(), long);

        let mixed = UnknownLen(&[1, 200, 300], Some("end"));
        let encoded = encode(&mixed).unwrap();
        assert_eq!(counted_len(&mixed).unwrap(), encoded.len());
        assert_eq!(
            decode::<Value>(&encoded).unwrap(),
            Value::Seq(vec![
                Value::U(1),
                Value::U(200),
                Value::U(300),
                Value::Str("end".into())
            ])
        );

        let encoded = encode(&UnknownLen(&[], None)).unwrap();
        assert_eq!(decode::<Vec<u8>>(&encoded).unwrap(), Vec::<u8>::new());

        let map = UnknownLenMap(&[(1, "a"), (2, "b")]);
        let encoded = encode(&map).unwrap();
        assert_eq!(counted_len(&map).unwrap(), encoded.len());
        let decoded: BTreeMap<u8, String> = decode(&encoded).unwrap();
        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded.get(&2).map(String::as_str), Some("b"));
    }

    #[test]
    fn declared_length_must_match() {
        assert!(matches!(encode(&LyingLen), Err(CodecError::CountMismatch)));
    }

    #[test]
    fn options_and_units() {
        rt(&Some(5u8));
        rt(&None::<u8>);
        rt(&Some("s".to_owned()));
        rt(&Some(vec![1u8, 2, 3]));
        rt(&Some(Some(3u8)));
        assert_eq!(encode(&None::<u8>).unwrap(), body(&[TAG_UNIT]));
        assert_eq!(encode(&Some(5u8)).unwrap(), body(&[TAG_UINT, 5]));
        assert_eq!(encode(&()).unwrap(), body(&[TAG_UNIT]));
    }

    #[test]
    fn structs_and_enums_round_trip() {
        rt(&outer());
        rt(&Inner {
            id: 0,
            name: "n".into(),
        });
        let plain = rt(&Kind::Plain);
        assert_eq!(plain, body(&[TAG_STR, 5, b'P', b'l', b'a', b'i', b'n']));
        let newtype = rt(&Kind::Newtype(vec![9, 8]));
        assert_eq!(newtype.get(2..4), Some(&[TAG_MAP, 1][..]));
        rt(&Kind::Tuple(0, 255, i32::MIN));
        rt(&Kind::Struct {
            inner: Inner {
                id: 3,
                name: "三".into(),
            },
            flag: false,
        });
        rt(&vec![outer(), outer()]);
    }

    #[test]
    fn struct_decodes_from_a_seq_like_serde_json() {
        let encoded = encode(&(7u32, "seven")).unwrap();
        let inner: Inner = decode(&encoded).unwrap();
        assert_eq!(
            inner,
            Inner {
                id: 7,
                name: "seven".into()
            }
        );
    }

    #[test]
    fn maps_round_trip() {
        let mut hash: HashMap<u64, Vec<u8>> = HashMap::new();
        hash.insert(0, vec![]);
        hash.insert(u64::MAX, vec![1, 2, 3]);
        hash.insert(128, vec![255; 40]);
        let encoded = rt_bin(&hash);
        assert_eq!(encoded.get(2..4), Some(&[TAG_MAP, 3][..]));
        let legacy: HashMap<u64, Vec<u8>> = decode(&serde_json::to_vec(&hash).unwrap()).unwrap();
        assert_eq!(legacy, hash);

        let mut single: HashMap<u64, Vec<u8>> = HashMap::new();
        single.insert(42, vec![4, 2]);
        rt(&single);

        // Struct keys: not representable in JSON, fine here.
        let mut tree: BTreeMap<Inner, Vec<Inner>> = BTreeMap::new();
        for id in 0..3 {
            let key = Inner {
                id,
                name: format!("k{id}"),
            };
            tree.insert(key.clone(), vec![key; id as usize]);
        }
        rt_bin(&tree);

        let mut strings: BTreeMap<String, i64> = BTreeMap::new();
        strings.insert("a".into(), -1);
        strings.insert("b".into(), 1);
        rt(&strings);
    }

    #[test]
    fn untagged_enums_round_trip() {
        rt(&Format::Int(0));
        rt(&Format::Int(u64::MAX));
        rt(&Format::Tagged(Tagged::MaxEpochs(5)));
        rt(&Format::Tagged(Tagged::KeepAll));
        // A Vec<u8> buffered through serde's Content must still be a seq of u8.
        rt(&UntaggedBlob::Blob {
            data: vec![0, 1, 127, 128, 255],
            n: 9,
        });
        rt(&UntaggedBlob::Blob { data: vec![], n: 0 });
        rt(&UntaggedBlob::Empty { items: vec![] });
        rt(&UntaggedBlob::Empty {
            items: vec!["a".into()],
        });
        rt(&UntaggedBlob::Num(3));
    }

    #[test]
    fn default_and_skip_fields() {
        let value = Lenient {
            a: 1,
            b: vec![1, 2],
            c: 0,
        };
        rt(&value);
        // `c` is skipped on write and defaulted on read.
        let skipped: Lenient = decode(
            &encode(&Lenient {
                a: 1,
                b: vec![1, 2],
                c: 77,
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(skipped, value);
        // A missing `b` takes its default; a missing `a` is an error.
        let old: Lenient = decode(&encode(&LenientOld { a: 4 }).unwrap()).unwrap();
        assert_eq!(
            old,
            Lenient {
                a: 4,
                b: vec![],
                c: 0
            }
        );
        let empty: BTreeMap<String, u8> = BTreeMap::new();
        assert!(matches!(
            decode::<Lenient>(&encode(&empty).unwrap()),
            Err(CodecError::MissingField("a"))
        ));
        // Unknown fields are skipped whatever their shape.
        let mut extra: BTreeMap<String, Value2> = BTreeMap::new();
        extra.insert("a".into(), Value2::Num(9));
        extra.insert("zzz".into(), Value2::Deep(vec![vec![outer()]]));
        let read: Lenient = decode(&encode(&extra).unwrap()).unwrap();
        assert_eq!(read.a, 9);
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(untagged)]
    enum Value2 {
        Num(u32),
        Deep(Vec<Vec<Outer>>),
    }

    #[test]
    fn serialize_bytes_types_round_trip() {
        let blob = Blob(vec![0, 1, 2, 254, 255]);
        let encoded = rt(&blob);
        assert_eq!(encoded, body(&[TAG_BYTES, 5, 0, 1, 2, 254, 255]));
        rt(&Blob(vec![]));
        // deserialize_any on 0x06 gives bytes; on 0x0A a seq of u8.
        assert_eq!(
            decode::<Value>(&encoded).unwrap(),
            Value::Bytes(vec![0, 1, 2, 254, 255])
        );
        assert_eq!(
            decode::<Value>(&encode(&vec![7u8, 8]).unwrap()).unwrap(),
            Value::Seq(vec![Value::U(7), Value::U(8)])
        );
        // Either byte form reads as Vec<u8>, as the compat blob and via byte_buf.
        let packed = encode(&vec![0u8, 1, 2, 254, 255]).unwrap();
        assert_eq!(decode::<Vec<u8>>(&encoded).unwrap(), blob.0);
        assert_eq!(decode::<Blob>(&packed).unwrap(), blob);
        assert_eq!(decode::<ByteBufReader>(&packed).unwrap().0, blob.0);
        assert_eq!(decode::<ByteBufReader>(&encoded).unwrap().0, blob.0);
        assert_eq!(decode::<[u8; 5]>(&encoded).unwrap(), [0, 1, 2, 254, 255]);
        rt(&ByteBufReader(vec![3, 2, 1]));
        // A general seq of integers also reads through deserialize_byte_buf.
        let general = body(&[TAG_SEQ, 2, TAG_UINT, 1, TAG_UINT, 2]);
        assert_eq!(decode::<ByteBufReader>(&general).unwrap().0, vec![1, 2]);
        assert_eq!(decode::<Vec<u8>>(&general).unwrap(), vec![1, 2]);
    }

    #[test]
    fn legacy_json_is_still_read() {
        let value = outer();
        let json = serde_json::to_vec(&value).unwrap();
        assert_eq!(decode::<Outer>(&json).unwrap(), value);
        assert_eq!(decode::<Vec<u8>>(b"[1,2,3]").unwrap(), vec![1, 2, 3]);
        assert_eq!(decode::<Option<u8>>(b"null").unwrap(), None);
        assert!(matches!(
            decode::<Vec<u8>>(b"[1,2"),
            Err(CodecError::LegacyJson(_))
        ));
        assert!(matches!(decode::<u8>(b""), Err(CodecError::LegacyJson(_))));
        assert!(matches!(
            decode::<u8>(&[0xB5]),
            Err(CodecError::LegacyJson(_))
        ));
    }

    // ---- rejections -------------------------------------------------------

    #[test]
    fn trailing_bytes_are_rejected() {
        for sample in samples() {
            let mut bytes = sample;
            bytes.push(0);
            assert!(decode::<Value>(&bytes).is_err());
            assert!(decode::<de::IgnoredAny>(&bytes).is_err());
        }
        let mut bytes = encode(&outer()).unwrap();
        bytes.push(0);
        assert!(matches!(
            decode::<Outer>(&bytes),
            Err(CodecError::TrailingBytes)
        ));
        assert!(matches!(
            decode::<u8>(&body(&[TAG_UINT, 1, TAG_UINT, 1])),
            Err(CodecError::TrailingBytes)
        ));
    }

    fn samples() -> Vec<Vec<u8>> {
        vec![
            encode(&outer()).unwrap(),
            encode(&u64::MAX).unwrap(),
            encode(&i64::MIN).unwrap(),
            encode(&1.5f64).unwrap(),
            encode(&"日本語").unwrap(),
            encode(&vec![vec![1u8, 2], vec![3]]).unwrap(),
            encode(&Blob(vec![1, 2, 3])).unwrap(),
            encode(&Kind::Tuple(1, 2, -3)).unwrap(),
            encode(&(1u8, 200u8, "s")).unwrap(),
            encode(&Format::Tagged(Tagged::MaxEpochs(5))).unwrap(),
        ]
    }

    #[test]
    fn every_truncation_is_rejected() {
        fn check<T: Serialize + DeserializeOwned + Debug>(value: &T) {
            let encoded = encode(value).unwrap();
            for len in 0..encoded.len() {
                let prefix = encoded.get(..len).unwrap();
                assert!(decode::<T>(prefix).is_err(), "prefix {len} decoded");
                assert!(decode::<Value>(prefix).is_err(), "prefix {len} decoded");
                assert!(decode::<de::IgnoredAny>(prefix).is_err());
            }
        }
        check(&outer());
        check(&u64::MAX);
        check(&i64::MIN);
        check(&1.5f64);
        check(&"日本語".to_owned());
        check(&vec![vec![1u8, 2], vec![3]]);
        check(&Blob(vec![1, 2, 3]));
        check(&Kind::Tuple(1, 2, -3));
        check(&Kind::Plain);
        check(&Format::Tagged(Tagged::MaxEpochs(5)));
        check(&UntaggedBlob::Blob {
            data: vec![1, 2, 3],
            n: 1,
        });
        check(&[7u8; 32]);
        assert!(matches!(decode::<Value>(&MAGIC), Err(CodecError::Truncated)));
        assert!(matches!(
            decode::<Option<u8>>(&MAGIC),
            Err(CodecError::Truncated)
        ));
        assert!(matches!(
            decode::<de::IgnoredAny>(&MAGIC),
            Err(CodecError::Truncated)
        ));
    }

    #[test]
    fn counts_larger_than_the_input_are_rejected() {
        for tag in [TAG_SEQ, TAG_MAP, TAG_PACKED, TAG_BYTES, TAG_STR] {
            for bytes in [
                body(&[tag, 5, 0]),
                body(&[tag, 1]),
                body(&[tag, 0xFF, 0xFF, 0xFF, 0xFF, 0x0F, 0]),
                body(&[tag, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01]),
            ] {
                assert!(matches!(
                    decode::<Value>(&bytes),
                    Err(CodecError::LengthExceedsInput)
                ));
                assert!(matches!(
                    decode::<de::IgnoredAny>(&bytes),
                    Err(CodecError::LengthExceedsInput)
                ));
                assert!(decode::<Vec<u8>>(&bytes).is_err());
                assert!(decode::<Vec<String>>(&bytes).is_err());
                assert!(decode::<ByteBufReader>(&bytes).is_err());
            }
        }
        // A map entry needs two bytes: one entry with one byte left is too many.
        assert!(matches!(
            decode::<Value>(&body(&[TAG_MAP, 1, 0])),
            Err(CodecError::LengthExceedsInput)
        ));
    }

    #[test]
    fn bad_varints_are_rejected() {
        let non_minimal: [&[u8]; 3] = [&[0x80, 0x00], &[0xFF, 0x80, 0x00], &[0x80, 0x80, 0x00]];
        for tail in non_minimal {
            for tag in [TAG_UINT, TAG_SINT, TAG_SEQ, TAG_BYTES] {
                let mut bytes = vec![tag];
                bytes.extend_from_slice(tail);
                assert!(matches!(
                    decode::<Value>(&body(&bytes)),
                    Err(CodecError::InvalidVarint)
                ));
                assert!(matches!(
                    decode::<de::IgnoredAny>(&body(&bytes)),
                    Err(CodecError::InvalidVarint)
                ));
            }
        }
        // Eleven bytes.
        let mut overlong = vec![TAG_UINT];
        overlong.extend_from_slice(&[0x80; 10]);
        overlong.push(0x01);
        assert!(matches!(
            decode::<u64>(&body(&overlong)),
            Err(CodecError::InvalidVarint)
        ));
        // Ten bytes, but more than 64 bits.
        let mut overflow = vec![TAG_UINT];
        overflow.extend_from_slice(&[0xFF; 9]);
        overflow.push(0x02);
        assert!(matches!(
            decode::<u64>(&body(&overflow)),
            Err(CodecError::InvalidVarint)
        ));
        let mut overflow = vec![TAG_UINT];
        overflow.extend_from_slice(&[0xFF; 9]);
        overflow.push(0x7F);
        assert!(matches!(
            decode::<u64>(&body(&overflow)),
            Err(CodecError::InvalidVarint)
        ));
        // Ten continuation bytes and nothing else.
        let mut unterminated = vec![TAG_UINT];
        unterminated.extend_from_slice(&[0xFF; 10]);
        assert!(decode::<u64>(&body(&unterminated)).is_err());
    }

    #[test]
    fn invalid_utf8_is_rejected() {
        for bytes in [
            body(&[TAG_STR, 1, 0xFF]),
            body(&[TAG_STR, 2, 0xC3, 0x28]),
            body(&[TAG_STR, 3, 0xED, 0xA0, 0x80]),
        ] {
            assert!(matches!(
                decode::<String>(&bytes),
                Err(CodecError::InvalidUtf8)
            ));
            assert!(matches!(
                decode::<Value>(&bytes),
                Err(CodecError::InvalidUtf8)
            ));
            assert!(matches!(
                decode::<de::IgnoredAny>(&bytes),
                Err(CodecError::InvalidUtf8)
            ));
            assert!(decode::<Kind>(&bytes).is_err());
        }
    }

    #[test]
    fn unknown_tags_are_rejected() {
        for tag in [0x0Bu8, 0x0C, 0x10, 0x7F, 0x80, 0xB5, 0xFF] {
            assert!(matches!(
                decode::<Value>(&body(&[tag])),
                Err(CodecError::InvalidTag)
            ));
            assert!(matches!(
                decode::<de::IgnoredAny>(&body(&[tag, 0])),
                Err(CodecError::InvalidTag)
            ));
            assert!(decode::<u8>(&body(&[tag, 0])).is_err());
            assert!(decode::<Option<u8>>(&body(&[tag, 0])).is_err());
            assert!(decode::<Vec<u8>>(&body(&[TAG_SEQ, 1, tag])).is_err());
        }
    }

    fn nested_seqs(depth: usize) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        for _ in 0..depth {
            bytes.extend_from_slice(&[TAG_SEQ, 1]);
        }
        bytes.push(TAG_UNIT);
        bytes
    }

    #[test]
    fn nesting_is_limited_to_128() {
        assert!(decode::<Value>(&nested_seqs(128)).is_ok());
        assert!(decode::<de::IgnoredAny>(&nested_seqs(128)).is_ok());
        assert!(matches!(
            decode::<Value>(&nested_seqs(129)),
            Err(CodecError::DepthExceeded)
        ));
        assert!(matches!(
            decode::<de::IgnoredAny>(&nested_seqs(129)),
            Err(CodecError::DepthExceeded)
        ));
        assert!(decode::<Value>(&nested_seqs(5000)).is_err());

        // Maps count too.
        let mut maps = MAGIC.to_vec();
        for _ in 0..129 {
            maps.extend_from_slice(&[TAG_MAP, 1, TAG_UNIT]);
        }
        maps.push(TAG_UNIT);
        assert!(matches!(
            decode::<Value>(&maps),
            Err(CodecError::DepthExceeded)
        ));
        assert!(matches!(
            decode::<de::IgnoredAny>(&maps),
            Err(CodecError::DepthExceeded)
        ));
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    enum Chain {
        End,
        Link(Box<Chain>),
        Maybe(Option<Box<Chain>>),
    }

    #[test]
    fn writer_enforces_the_same_depth_limit() {
        let mut chain = Chain::End;
        for _ in 0..128 {
            chain = Chain::Link(Box::new(chain));
        }
        let encoded = encode(&chain).unwrap();
        assert_eq!(decode::<Chain>(&encoded).unwrap(), chain);
        let deeper = Chain::Link(Box::new(chain));
        assert!(matches!(encode(&deeper), Err(CodecError::DepthExceeded)));

        // Some counts as a level on both sides.
        let mut chain = Chain::End;
        for _ in 0..64 {
            chain = Chain::Maybe(Some(Box::new(chain)));
        }
        let encoded = encode(&chain).unwrap();
        assert_eq!(decode::<Chain>(&encoded).unwrap(), chain);
        let deeper = Chain::Maybe(Some(Box::new(chain)));
        assert!(matches!(encode(&deeper), Err(CodecError::DepthExceeded)));
    }

    #[test]
    fn enum_maps_need_exactly_one_entry() {
        let zero = body(&[TAG_MAP, 0]);
        assert!(matches!(
            decode::<Kind>(&zero),
            Err(CodecError::InvalidEnum)
        ));
        let two = body(&[
            TAG_MAP, 2, TAG_STR, 5, b'P', b'l', b'a', b'i', b'n', TAG_UNIT, TAG_STR, 5, b'P',
            b'l', b'a', b'i', b'n', TAG_UNIT,
        ]);
        assert!(matches!(decode::<Kind>(&two), Err(CodecError::InvalidEnum)));
        // One entry with a unit variant and null content is accepted, like serde_json.
        let one = body(&[TAG_MAP, 1, TAG_STR, 5, b'P', b'l', b'a', b'i', b'n', TAG_UNIT]);
        assert_eq!(decode::<Kind>(&one).unwrap(), Kind::Plain);
        // Other shapes are not enums.
        for bytes in [
            body(&[TAG_UINT, 0]),
            body(&[TAG_UNIT]),
            body(&[TAG_SEQ, 0]),
            body(&[TAG_PACKED, 1, 0]),
            body(&[TAG_BYTES, 0]),
        ] {
            assert!(matches!(
                decode::<Kind>(&bytes),
                Err(CodecError::InvalidEnum)
            ));
        }
        assert!(matches!(
            decode::<Kind>(&encode(&"Nope").unwrap()),
            Err(CodecError::UnknownVariant)
        ));
    }

    #[test]
    fn errors_do_not_echo_values() {
        let error = decode::<u64>(&encode(&"s3cret-value").unwrap()).unwrap_err();
        let text = format!("{error} {error:?}");
        assert!(!text.contains("s3cret"), "{text}");
        let error = decode::<Kind>(&encode(&"s3cret-variant").unwrap()).unwrap_err();
        let text = format!("{error} {error:?}");
        assert!(!text.contains("s3cret"), "{text}");
        let error = decode::<u64>(br#""s3cret-json""#).unwrap_err();
        let text = format!("{error} {error:?}");
        assert!(!text.contains("s3cret"), "{text}");
    }

    // ---- fuzz -------------------------------------------------------------

    struct XorShift(u64);

    impl XorShift {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, bound: usize) -> usize {
            (self.next() % (bound.max(1) as u64)) as usize
        }
    }

    fn decode_all_targets(bytes: &[u8]) -> usize {
        let mut accepted = 0;
        accepted += usize::from(decode::<Value>(bytes).is_ok());
        accepted += usize::from(decode::<de::IgnoredAny>(bytes).is_ok());
        accepted += usize::from(decode::<Outer>(bytes).is_ok());
        accepted += usize::from(decode::<Inner>(bytes).is_ok());
        accepted += usize::from(decode::<Kind>(bytes).is_ok());
        accepted += usize::from(decode::<Vec<Kind>>(bytes).is_ok());
        accepted += usize::from(decode::<Vec<u8>>(bytes).is_ok());
        accepted += usize::from(decode::<[u8; 32]>(bytes).is_ok());
        accepted += usize::from(decode::<Vec<Vec<u8>>>(bytes).is_ok());
        accepted += usize::from(decode::<Blob>(bytes).is_ok());
        accepted += usize::from(decode::<ByteBufReader>(bytes).is_ok());
        accepted += usize::from(decode::<Format>(bytes).is_ok());
        accepted += usize::from(decode::<UntaggedBlob>(bytes).is_ok());
        accepted += usize::from(decode::<Lenient>(bytes).is_ok());
        accepted += usize::from(decode::<HashMap<u64, Vec<u8>>>(bytes).is_ok());
        accepted += usize::from(decode::<(u8, String, Option<i64>)>(bytes).is_ok());
        accepted += usize::from(decode::<String>(bytes).is_ok());
        accepted += usize::from(decode::<f64>(bytes).is_ok());
        accepted
    }

    #[test]
    fn fuzz_never_panics() {
        let seeds = samples();
        let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
        let mut accepted = 0usize;
        for round in 0..20_000usize {
            let mut bytes = if round % 2 == 0 {
                // Random body biased towards valid tags.
                let len = rng.below(48);
                let mut bytes = MAGIC.to_vec();
                for _ in 0..len {
                    let raw = rng.next();
                    let byte = if raw & 0x300 == 0 {
                        (raw >> 16) as u8
                    } else {
                        ((raw >> 16) % 12) as u8
                    };
                    bytes.push(byte);
                }
                bytes
            } else {
                seeds.get(rng.below(seeds.len())).cloned().unwrap()
            };
            if round % 2 == 1 {
                for _ in 0..=rng.below(3) {
                    let at = 2 + rng.below(bytes.len().saturating_sub(2));
                    match rng.below(4) {
                        0 => {
                            if let Some(slot) = bytes.get_mut(at) {
                                *slot ^= 1 << rng.below(8);
                            }
                        }
                        1 => {
                            if let Some(slot) = bytes.get_mut(at) {
                                *slot = rng.next() as u8;
                            }
                        }
                        2 => bytes.truncate(at.max(2)),
                        _ => bytes.insert(at.min(bytes.len()), rng.next() as u8),
                    }
                }
            }
            accepted += decode_all_targets(&bytes);
        }
        // The loop exercises accepting paths too, not only early rejections.
        assert!(accepted > 1_000, "only {accepted} inputs were accepted");
    }

    #[test]
    fn names_and_negative_integers_have_one_encoding() {
        // The written form of Inner { id: 7, name: "x" } decodes.
        let named = body(&[
            TAG_MAP, 2, TAG_STR, 2, b'i', b'd', TAG_UINT, 7, TAG_STR, 4, b'n', b'a', b'm', b'e',
            TAG_STR, 1, b'x',
        ]);
        assert_eq!(
            decode::<Inner>(&named).unwrap(),
            Inner { id: 7, name: "x".into() }
        );
        // Fields chosen by index or named by a byte string are rejected.
        let by_index = body(&[TAG_MAP, 2, TAG_UINT, 0, TAG_UINT, 7, TAG_UINT, 1, TAG_STR, 1, b'x']);
        assert!(decode::<Inner>(&by_index).is_err());
        let by_bytes = body(&[
            TAG_MAP, 2, TAG_BYTES, 2, b'i', b'd', TAG_UINT, 7, TAG_STR, 4, b'n', b'a', b'm', b'e',
            TAG_STR, 1, b'x',
        ]);
        assert!(decode::<Inner>(&by_bytes).is_err());
        // A variant chosen by index is rejected; by name it decodes.
        let variant_index = body(&[TAG_MAP, 1, TAG_UINT, 1, TAG_PACKED, 1, 9]);
        assert!(decode::<Kind>(&variant_index).is_err());
        let variant_name = body(&[
            TAG_MAP, 1, TAG_STR, 7, b'N', b'e', b'w', b't', b'y', b'p', b'e', TAG_PACKED, 1, 9,
        ]);
        assert_eq!(decode::<Kind>(&variant_name).unwrap(), Kind::Newtype(vec![9]));
        // 0x04 carries negative values only (writers use 0x03 otherwise).
        assert!(decode::<u64>(&body(&[TAG_SINT, 2])).is_err());
        assert!(decode::<i64>(&body(&[TAG_SINT, 0])).is_err());
        assert_eq!(decode::<i64>(&body(&[TAG_SINT, 1])).unwrap(), -1);
        // Skipping an unknown field applies the same rule.
        assert!(decode::<serde::de::IgnoredAny>(&body(&[TAG_SINT, 2])).is_err());
    }
}

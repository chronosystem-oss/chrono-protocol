// Created by Kimiharu Miyakoshi on 2026/10/25.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: MIT
//! Immutable byte ownership. Cloning shares bytes; every storage write replaces
//! the whole value. JSON remains exactly the legacy Vec<u8> array representation.
use zeroize::Zeroize;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{
    fmt,
    hash::{Hash, Hasher},
    ops::Deref,
    sync::Arc,
};
/// Preserve volatile erasure and zeroize's fences while issuing fewer stores.
pub(crate) fn wipe_bytes(bytes: &mut [u8]) {
    // SAFETY: every bit pattern is a valid u128. align_to_mut provides
    // disjoint slices with an aligned middle and keeps both byte tails.
    let (head, words, tail) = unsafe { bytes.align_to_mut::<u128>() };
    head.zeroize();
    words.zeroize();
    tail.zeroize();
}

struct Inner {
    bytes: Vec<u8>,
    json_array_bound: Option<usize>,
}
impl Drop for Inner {
    fn drop(&mut self) {
        wipe_bytes(&mut self.bytes);
        self.bytes.spare_capacity_mut().zeroize();
        #[cfg(test)]
        DROP_PROBE.with(|probe| probe.set((probe.get().0+1,self.bytes.iter().all(|b| *b==0))));
    }
}
#[cfg(test)]
std::thread_local! { static DROP_PROBE: std::cell::Cell<(usize,bool)> = const { std::cell::Cell::new((0,false)) }; }
#[derive(Clone)]
pub struct SharedValue(Arc<Inner>);
impl SharedValue {
    /// Exact length of serde_json's compact Vec<u8> array, counted on demand.
    /// Overflow fails closed; no serializer is run and no secret JSON buffer is
    /// allocated to size it.
    pub fn json_array_len(&self) -> Option<usize> {
        json_byte_array_len(&self.0.bytes)
    }
    /// Cached upper bound of `json_array_len` (`4 * n + 1`, or 2 when empty).
    /// Limits accept when the bound fits and count exactly only when it does not.
    pub fn json_array_bound(&self) -> Option<usize> {
        self.0.json_array_bound
    }
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
/// Upper bound of `json_byte_array_len` from the length alone: each byte is at
/// most three digits plus one separator, so `4 * n + 1` covers both brackets.
pub(crate) fn json_byte_array_bound(len: usize) -> Option<usize> {
    if len == 0 {
        return Some(2);
    }
    len.checked_mul(4)?.checked_add(1)
}

pub(crate) fn json_byte_array_len(bytes: &[u8]) -> Option<usize> {
    if bytes.is_empty() {
        return Some(2);
    }
    // Brackets + commas + at least one digit per byte = 2*n + 1.
    let base = bytes.len().checked_mul(2)?.checked_add(1)?;
    // base success proves extra <= 2*n <= usize::MAX-1, so the sum cannot
    // overflow. Keep the final checked addition and the caller's exact budget.
    // Narrow partial sums let the compiler vectorize byte comparisons.
    // Each byte adds at most two, so a block contributes at most 32768.
    let extra: usize = bytes
        .chunks(16 * 1024)
        .map(|block| {
            let digits: u16 = block
                .iter()
                .map(|b| u16::from(*b >= 10) + u16::from(*b >= 100))
                .sum();
            usize::from(digits)
        })
        .sum();
    base.checked_add(extra)
}

impl From<Vec<u8>> for SharedValue {
    fn from(bytes: Vec<u8>) -> Self {
        let json_array_bound = json_byte_array_bound(bytes.len());
        Self(Arc::new(Inner {
            bytes,
            json_array_bound,
        }))
    }
}
impl AsRef<[u8]> for SharedValue {
    fn as_ref(&self) -> &[u8] {
        &self.0.bytes
    }
}
impl Deref for SharedValue {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
}
impl PartialEq for SharedValue {
    fn eq(&self, other: &Self) -> bool {
        self.ptr_eq(other) || self.as_ref() == other.as_ref()
    }
}
impl Eq for SharedValue {}
impl Hash for SharedValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_ref().hash(state)
    }
}
impl fmt::Debug for SharedValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SharedValue")
            .field("length", &self.len())
            .finish_non_exhaustive()
    }
}
impl Serialize for SharedValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.bytes.serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for SharedValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<u8>::deserialize(deserializer).map(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn last_arc_wipes_actual_bytes_before_release() {
        DROP_PROBE.with(|probe| probe.set((0,false)));
        let value = SharedValue::from(vec![7;1024]);
        let retained = value.clone();
        drop(value);
        DROP_PROBE.with(|probe| assert_eq!(probe.get().0,0));
        assert!(retained.iter().all(|b| *b==7));
        drop(retained);
        DROP_PROBE.with(|probe| assert_eq!(probe.get(),(1,true)));
    }
    #[test]
    fn exact_json_cache_and_legacy_array_compatibility() {
        for length in [0, 1, 9, 10, 99, 100, 255, 256, 1024, 65536] {
            let bytes: Vec<u8> = (0..length).map(|v| (v % 256) as u8).collect();
            let shared: SharedValue = bytes.clone().into();
            let legacy = serde_json::to_vec(&bytes).unwrap();
            assert_eq!(serde_json::to_vec(&shared).unwrap(), legacy);
            assert_eq!(shared.json_array_len(), Some(legacy.len()));
            let reopened: SharedValue = serde_json::from_slice(&legacy).unwrap();
            assert_eq!(reopened, shared);
            assert!(!reopened.ptr_eq(&shared));
            let clone = shared.clone();
            assert!(clone.ptr_eq(&shared));
            assert_eq!(clone.as_ptr(), shared.as_ptr());
        }
    }
    fn old_length(bytes: &[u8]) -> Option<usize> {
        if bytes.is_empty() {
            Some(2)
        } else {
            bytes.iter().fold(bytes.len().checked_add(1), |sum, b| {
                sum.and_then(|v| {
                    v.checked_add(if *b < 10 {
                        1
                    } else if *b < 100 {
                        2
                    } else {
                        3
                    })
                })
            })
        }
    }
    fn assert_exact(bytes: &[u8]) {
        let expected = serde_json::to_vec(bytes).unwrap().len();
        assert_eq!(json_byte_array_len(bytes), Some(expected));
        assert_eq!(old_length(bytes), Some(expected));
    }
    #[test]
    fn threshold_length_full_u8_domain_matches_old_and_serde() {
        assert_exact(&[]);
        for a in 0..=u8::MAX {
            assert_exact(&[a]);
            for b in 0..=u8::MAX {
                assert_exact(&[a, b]);
            }
        }
    }
    #[test]
    fn threshold_length_random_unicode_and_large_serde_exact() {
        let mut state = 0x1b436e97a523cd80_u64;
        for n in [
            3, 9, 10, 99, 100, 255, 256, 1023, 1024, 65535, 65536, 1_572_864, 33_554_432,
        ] {
            let bytes: Vec<u8> = (0..n)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state as u8
                })
                .collect();
            assert_exact(&bytes);
        }
        let unicode_json = serde_json::to_vec(&serde_json::json!({
            "public_dummy":"ありがとう🌐العربية français 中文", "numbers":[9,10,99,100,255]
        }))
        .unwrap();
        assert_exact(&unicode_json);
    }
    #[test]
    fn threshold_length_virtual_32_and_64_bit_overflow_matches_old_model() {
        // Positive additions are monotonic: aggregating old digit additions
        // cannot hide an intermediate overflow. No impossible slice is made.
        let add = |a: u128, b: u128, max: u128| a.checked_add(b).filter(|v| *v <= max);
        for max in [u128::from(u32::MAX), u128::from(u64::MAX)] {
            for n in [
                0,
                1,
                2,
                max / 4,
                max / 2 - 1,
                max / 2,
                max / 2 + 1,
                max - 1,
                max,
            ] {
                for ge10 in [0, n / 2, n] {
                    for ge100 in [0, ge10 / 2, ge10] {
                        let old = if n == 0 {
                            Some(2)
                        } else {
                            add(n, 1, max)
                                .and_then(|v| add(v, n, max))
                                .and_then(|v| add(v, ge10, max))
                                .and_then(|v| add(v, ge100, max))
                        };
                        let candidate = if n == 0 {
                            Some(2)
                        } else {
                            n.checked_mul(2)
                                .filter(|v| *v <= max)
                                .and_then(|v| add(v, 1, max))
                                .and_then(|v| add(v, ge10 + ge100, max))
                        };
                        let truth = if n == 0 { 2 } else { 2 * n + 1 + ge10 + ge100 };
                        let expected = (truth <= max).then_some(truth);
                        assert_eq!(candidate, expected);
                        assert_eq!(old, expected);
                    }
                }
            }
        }
    }
    #[test]
    fn equal_hash_is_independent_of_arc_identity_and_debug_hides_bytes() {
        let a: SharedValue = vec![123, 201, 234].into();
        let b: SharedValue = vec![123, 201, 234].into();
        let hash = |v: &SharedValue| {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            v.hash(&mut h);
            h.finish()
        };
        assert_eq!(a, b);
        assert_eq!(hash(&a), hash(&b));
        assert_eq!(format!("{a:?}"), "SharedValue { length: 3, .. }");
    }
}

#[cfg(test)]
mod snapshot_format_tests {
    use super::*;
    #[derive(Serialize, Deserialize)]
    struct Legacy {
        kv: Vec<(Vec<u8>, Vec<u8>)>,
    }
    #[derive(Serialize, Deserialize)]
    struct Cow {
        kv: Vec<(Vec<u8>, SharedValue)>,
    }
    #[test]
    fn snapshot_kv_json_is_byte_identical_and_send_sync() {
        fn send_sync<T: Send + Sync>() {}
        send_sync::<SharedValue>();
        let legacy = Legacy {
            kv: vec![
                (vec![1, 23], vec![0, 9, 10, 99, 100, 255]),
                (vec![], vec![]),
            ],
        };
        let bytes = serde_json::to_vec(&legacy).unwrap();
        let cow: Cow = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(serde_json::to_vec(&cow).unwrap(), bytes);
        let back: Legacy = serde_json::from_slice(&serde_json::to_vec(&cow).unwrap()).unwrap();
        assert_eq!(back.kv, legacy.kv);
    }
}

#[test]
fn wipe_every_alignment_and_length_without_touching_neighbors() {
    for start in 0..16 {
        for len in 0..=65 {
            let mut bytes = [0x5a; 96];
            wipe_bytes(&mut bytes[start..start + len]);
            assert!(bytes[..start].iter().all(|&b| b == 0x5a));
            assert!(bytes[start..start + len].iter().all(|&b| b == 0));
            assert!(bytes[start + len..].iter().all(|&b| b == 0x5a));
        }
    }
}

#[test]
fn maximum_digits_across_partial_sum_boundaries() {
    for len in [16383, 16384, 16385, 32768, 32769] {
        assert_eq!(json_byte_array_len(&vec![255; len]), Some(4 * len + 1));
    }
}

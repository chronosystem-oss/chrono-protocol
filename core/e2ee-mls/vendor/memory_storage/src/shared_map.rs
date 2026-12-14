// Created by Kimiharu Miyakoshi on 2026/10/25.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: MIT
//! Private persistent map + legacy JSON sequence-size bound cache. Only complete
//! value replacement is exposed; no entry/get_mut escape can invalidate the cache.
//! The cache holds an upper bound; the exact size is counted only when a limit
//! check cannot be decided by the bound.
use crate::SharedValue;
use rpds::RedBlackTreeMapSync;
use serde::{
    de::{self, SeqAccess, Visitor},
    ser::SerializeSeq,
    Deserialize, Deserializer, Serialize, Serializer,
};
use std::{borrow::Borrow, fmt, ops::Index, sync::OnceLock};

type Tree = RedBlackTreeMapSync<Vec<u8>, SharedValue>;
pub type Iter<'a> = <&'a Tree as IntoIterator>::IntoIter;
#[derive(Clone)]
pub struct SharedMap {
    tree: Tree,
    json_array_bound: Option<usize>,
    /// Exact legacy size once counted. Unset until a limit check needs it,
    /// then kept by insert/remove from the changed entry alone; an overflow
    /// unsets it again.
    exact: OnceLock<Option<usize>>,
}
#[cfg(test)]
std::thread_local! { pub(crate) static EXACT_COUNTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
fn pair_exact(key: &[u8], value: &SharedValue) -> Option<usize> {
    crate::shared_value::json_byte_array_len(key)?
        .checked_add(value.json_array_len()?)?
        .checked_add(3)
}
fn known(exact: Option<usize>) -> OnceLock<Option<usize>> {
    exact.map_or_else(OnceLock::new, |value| OnceLock::from(Some(value)))
}
impl Default for SharedMap {
    fn default() -> Self {
        Self {
            tree: Tree::new_sync(),
            json_array_bound: Some(2),
            exact: OnceLock::new(),
        }
    }
}
/// Empty-start, strict-increasing builder. The tree owns all inserted bytes;
/// only this temporary builder borrows the previous input key for comparison.
/// No existing map/previous-key constructor is exposed.
pub struct SortedMapBuilder<'a> {
    map: SharedMap,
    previous: Option<&'a [u8]>,
}
impl<'a> SortedMapBuilder<'a> {
    fn new() -> Self {
        Self {
            map: SharedMap::default(),
            previous: None,
        }
    }
    pub fn json_array_bound(&self) -> Option<usize> {
        self.map.json_array_bound()
    }
    /// Whether `fixed` plus the exact legacy size fits `limit`. Decided by the
    /// bound when possible; otherwise the exact size is counted once and kept.
    pub fn fits(&self, fixed: usize, limit: usize) -> bool {
        self.map.json_array_len_within(fixed, limit).is_some()
    }
    pub fn push(&mut self, key: &'a [u8], value_bytes: &[u8]) -> Result<(), &'static str> {
        if self.previous.is_some_and(|previous| previous >= key) {
            return Err("storage keys must be strictly increasing");
        }
        // Keep the old decoder's order-before-allocation error behavior.
        let value: SharedValue = value_bytes.to_vec().into();
        let comma = usize::from(!self.map.is_empty());
        let pair = crate::shared_value::json_byte_array_bound(key.len())
            .and_then(|n| n.checked_add(value.json_array_bound()?))
            .and_then(|n| n.checked_add(3))
            .ok_or("storage size overflow")?;
        let next = self
            .map
            .json_array_bound
            .and_then(|n| n.checked_add(comma))
            .and_then(|n| n.checked_add(pair))
            .ok_or("storage size overflow")?;
        // Once counted, the exact size follows every push from this entry only.
        let exact = match self.map.exact.get() {
            Some(Some(current)) => pair_exact(key, &value)
                .and_then(|pair| current.checked_add(comma)?.checked_add(pair)),
            _ => None,
        };
        // Empty start + strict order proves key absent; no old-value lookup.
        self.map.tree.insert_mut(key.to_vec(), value);
        self.map.json_array_bound = Some(next);
        self.map.exact = known(exact);
        self.previous = Some(key);
        Ok(())
    }
    pub fn finish(self) -> SharedMap {
        self.map
    }
}

impl SharedMap {
    pub fn sorted_builder<'a>() -> SortedMapBuilder<'a> {
        SortedMapBuilder::new()
    }
    pub fn try_from_iter<I, V>(entries: I) -> Result<Self, &'static str>
    where
        I: IntoIterator<Item = (Vec<u8>, V)>,
        V: Into<SharedValue>,
    {
        let mut map = Self::default();
        for (key, value) in entries {
            if map.contains_key(&key) {
                return Err("duplicate storage key");
            }
            map.insert(key, value.into());
        }
        Ok(map)
    }
    pub fn len(&self) -> usize {
        self.tree.size()
    }
    pub fn is_empty(&self) -> bool {
        self.tree.is_empty()
    }
    /// Cached upper bound of `json_array_len`.
    pub fn json_array_bound(&self) -> Option<usize> {
        self.json_array_bound
    }
    /// Exact length of the legacy JSON sequence. Counted over every key and
    /// value on first use, then kept. Use `json_array_len_within` for limit checks.
    pub fn json_array_len(&self) -> Option<usize> {
        *self.exact.get_or_init(|| self.count_exact())
    }
    fn count_exact(&self) -> Option<usize> {
        #[cfg(test)]
        EXACT_COUNTS.with(|n| n.set(n.get() + 1));
        let mut total: usize = 2;
        for (index, (key, value)) in self.iter().enumerate() {
            let pair = crate::shared_value::json_byte_array_len(key)?
                .checked_add(value.json_array_len()?)?
                .checked_add(3)?;
            total = total
                .checked_add(usize::from(index != 0))?
                .checked_add(pair)?;
        }
        Some(total)
    }
    /// `Some(size)` with `fixed + exact <= size <= limit` when the legacy JSON
    /// size fits `limit`, otherwise `None`. The bound decides without reading
    /// any value bytes; only a bound above the limit counts exactly.
    pub fn json_array_len_within(&self, fixed: usize, limit: usize) -> Option<usize> {
        if let Some(total) = self
            .json_array_bound
            .and_then(|bound| fixed.checked_add(bound))
        {
            if total <= limit {
                return Some(total);
            }
        }
        let total = fixed.checked_add(self.json_array_len()?)?;
        (total <= limit).then_some(total)
    }
    pub fn ptr_eq(&self, other: &Self) -> bool {
        self.tree.ptr_eq(&other.tree)
    }
    pub fn iter(&self) -> Iter<'_> {
        (&self.tree).into_iter()
    }
    pub fn keys(&self) -> impl Iterator<Item = &Vec<u8>> {
        self.tree.keys()
    }
    pub fn values(&self) -> impl Iterator<Item = &SharedValue> {
        self.tree.values()
    }
    pub fn get<Q: Ord + ?Sized>(&self, key: &Q) -> Option<&SharedValue>
    where
        Vec<u8>: Borrow<Q>,
    {
        self.tree.get(key)
    }
    pub fn contains_key<Q: Ord + ?Sized>(&self, key: &Q) -> bool
    where
        Vec<u8>: Borrow<Q>,
    {
        self.tree.contains_key(key)
    }
    pub fn insert(&mut self, key: Vec<u8>, value: SharedValue) -> Option<SharedValue> {
        let old = self.tree.get(&key).cloned();
        if old.as_ref().is_some_and(|old| old.ptr_eq(&value)) {
            return old;
        }
        // Equal keys have equal bounds. Compute only the changed key,
        // not every resident key or value in the provider/snapshot.
        let key_len = crate::shared_value::json_byte_array_bound(key.len());
        let pair = |v: &SharedValue| key_len?.checked_add(v.json_array_bound()?)?.checked_add(3);
        let next = (|| {
            let current = self.json_array_bound?;
            let new = pair(&value)?;
            if let Some(old) = &old {
                current.checked_sub(pair(old)?)?.checked_add(new)
            } else {
                current
                    .checked_add(usize::from(!self.is_empty()))?
                    .checked_add(new)
            }
        })();
        let exact = match self.exact.get() {
            Some(Some(current)) => (|| {
                let new = pair_exact(&key, &value)?;
                if let Some(old) = &old {
                    current.checked_sub(pair_exact(&key, old)?)?.checked_add(new)
                } else {
                    current
                        .checked_add(usize::from(!self.is_empty()))?
                        .checked_add(new)
                }
            })(),
            _ => None,
        };
        self.tree.insert_mut(key, value);
        self.json_array_bound = next;
        self.exact = known(exact);
        old
    }
    pub fn remove<Q: Ord + ?Sized>(&mut self, key: &Q) -> Option<SharedValue>
    where
        Vec<u8>: Borrow<Q>,
    {
        let (stored_key, value) = self.tree.get_key_value(key)?;
        let value = value.clone();
        let pair = crate::shared_value::json_byte_array_bound(stored_key.len())
            .and_then(|n| n.checked_add(value.json_array_bound()?))
            .and_then(|n| n.checked_add(3));
        let next = if self.len() == 1 {
            Some(2)
        } else {
            self.json_array_bound
                .and_then(|n| n.checked_sub(pair?))
                .and_then(|n| n.checked_sub(1))
        };
        let exact = match self.exact.get() {
            Some(Some(_)) if self.len() == 1 => Some(2),
            Some(Some(current)) => pair_exact(stored_key, &value)
                .and_then(|pair| current.checked_sub(pair)?.checked_sub(1)),
            _ => None,
        };
        self.tree.remove_mut(key);
        self.json_array_bound = next;
        self.exact = known(exact);
        Some(value)
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    /// The predicate is read-only. Build a local persistent successor and publish
    /// it once, so panic/failure before publication leaves the receiver unchanged.
    pub fn retain<F: FnMut(&Vec<u8>, &SharedValue) -> bool>(&mut self, mut keep: F) {
        let mut next = self.clone();
        for (key, value) in self.iter() {
            if !keep(key, value) {
                next.remove(key);
            }
        }
        *self = next;
    }
}
impl PartialEq for SharedMap {
    fn eq(&self, other: &Self) -> bool {
        self.tree == other.tree
    }
}
impl Eq for SharedMap {}
impl fmt::Debug for SharedMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SharedMap")
            .field("length", &self.len())
            .finish_non_exhaustive()
    }
}
impl<'a> IntoIterator for &'a SharedMap {
    type Item = (&'a Vec<u8>, &'a SharedValue);
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<Q: Ord + ?Sized> Index<&Q> for SharedMap
where
    Vec<u8>: Borrow<Q>,
{
    type Output = SharedValue;
    fn index(&self, key: &Q) -> &Self::Output {
        self.get(key).expect("missing storage key")
    }
}
impl Serialize for SharedMap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for pair in self.iter() {
            seq.serialize_element(&pair)?;
        }
        seq.end()
    }
}
impl<'de> Deserialize<'de> for SharedMap {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct MapVisitor;
        impl<'de> Visitor<'de> for MapVisitor {
            type Value = SharedMap;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("legacy storage key/value sequence")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut map = SharedMap::default();
                while let Some((key, value)) = seq.next_element::<(Vec<u8>, SharedValue)>()? {
                    if map.contains_key(&key) {
                        return Err(de::Error::custom("duplicate storage key"));
                    }
                    map.insert(key, value);
                }
                Ok(map)
            }
        }
        deserializer.deserialize_seq(MapVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bound_of(map: &SharedMap) -> usize {
        let pairs: usize = map
            .iter()
            .map(|(k, v)| {
                crate::shared_value::json_byte_array_bound(k.len()).unwrap()
                    + crate::shared_value::json_byte_array_bound(v.len()).unwrap()
                    + 3
            })
            .sum();
        2 + pairs + map.len().saturating_sub(1)
    }
    fn check(map: &SharedMap) {
        let exact = serde_json::to_vec(map).unwrap().len();
        assert_eq!(map.json_array_len(), Some(exact));
        assert_eq!(map.json_array_bound(), Some(bound_of(map)));
        assert!(map.json_array_bound().unwrap() >= exact);
    }
    #[test]
    fn sorted_builder_matches_general_insert_and_owns_returned_keys() {
        let map = {
            let keys = [vec![], vec![0], vec![0, 1], vec![10], vec![255]];
            let mut builder = SharedMap::sorted_builder();
            let mut general = SharedMap::default();
            for (i, key) in keys.iter().enumerate() {
                let value: SharedValue = if i == 0 {
                    vec![]
                } else {
                    vec![i as u8, 99, 100, 255]
                }
                .into();
                builder.push(key, value.as_ref()).unwrap();
                general.insert(key.clone(), value);
                assert_eq!(builder.json_array_bound(), general.json_array_bound());
            }
            let result = builder.finish();
            assert_eq!(
                serde_json::to_vec(&result).unwrap(),
                serde_json::to_vec(&general).unwrap()
            );
            result
        };
        // Source keys and builder are gone; returned map contains owned keys.
        assert_eq!(map.len(), 5);
        check(&map);
        fn send_sync<T: Send + Sync>() {}
        send_sync::<SharedMap>();
        send_sync::<SortedMapBuilder<'static>>();
    }
    #[test]
    fn sorted_builder_duplicate_descending_fail_without_partial_changes() {
        let mut builder = SharedMap::sorted_builder();
        builder.push(&[], &[]).unwrap();
        assert!(builder.push(&[], &[1]).is_err());
        builder.push(&[2], &[3]).unwrap();
        let before = builder.json_array_bound();
        assert!(builder.push(&[2], &[4]).is_err());
        assert!(builder.push(&[1], &[5]).is_err());
        assert_eq!(builder.json_array_bound(), before);
        builder.push(&[3], &[6]).unwrap();
        let map = builder.finish();
        assert_eq!(map.len(), 3);
        assert_eq!(map.get(&[2][..]).unwrap().as_ref(), &[3]);
        check(&map);
    }
    #[test]
    fn sorted_builder_checked_overflow_does_not_insert_or_advance_previous() {
        let mut builder = SharedMap::sorted_builder();
        builder.push(&[2], &[1]).unwrap();
        builder.map.json_array_bound = Some(usize::MAX);
        assert!(builder.push(&[3], &[1]).is_err());
        assert_eq!(builder.map.len(), 1);
        assert_eq!(builder.previous, Some(&[2][..]));
        assert_eq!(builder.map.json_array_bound(), Some(usize::MAX));
        assert_eq!(
            SharedMap::sorted_builder().finish().json_array_len(),
            Some(2)
        );
    }
    #[test]
    fn ordered_legacy_sequence_and_duplicate_rejection() {
        let old = vec![
            (vec![2, 10], vec![1, 99, 255]),
            (vec![0], vec![]),
            (vec![2, 9], vec![0]),
        ];
        let json = serde_json::to_vec(&old).unwrap();
        let map: SharedMap = serde_json::from_slice(&json).unwrap();
        let mut sorted = old;
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            serde_json::to_vec(&map).unwrap(),
            serde_json::to_vec(&sorted).unwrap()
        );
        check(&map);
        assert!(serde_json::from_str::<SharedMap>("[[[1],[2]],[[1],[3]]]").is_err());
        assert!(serde_json::from_str::<SharedMap>("{}").is_err());
        assert!(serde_json::from_str::<SharedMap>("[[[1],[2],[3]]]").is_err());
    }
    #[test]
    fn checked_cache_tracks_insert_replace_remove_clear_and_noop() {
        let mut map = SharedMap::default();
        check(&map);
        for i in 0..256u16 {
            map.insert(
                i.to_be_bytes().to_vec(),
                vec![(i % 256) as u8; usize::from(i % 17)].into(),
            );
            check(&map);
        }
        for i in 0..256u16 {
            let key = i.to_be_bytes().to_vec();
            let value: SharedValue = vec![255; usize::from(i % 19)].into();
            assert!(map.insert(key.clone(), value.clone()).is_some());
            check(&map);
            assert!(map.insert(key, value).is_some());
            check(&map);
        }
        assert!(map.remove(b"missing".as_slice()).is_none());
        check(&map);
        for i in 0..256u16 {
            map.remove(i.to_be_bytes().as_slice());
            check(&map);
        }
        assert!(map.is_empty());
        map.insert(vec![], vec![255].into());
        check(&map);
        map.clear();
        assert_eq!(map.json_array_len(), Some(2));
    }
    #[test]
    fn clone_is_structurally_shared_and_writes_do_not_mutate_base() {
        fn send_sync<T: Send + Sync>() {}
        send_sync::<SharedMap>();
        let mut base = SharedMap::default();
        for i in 0..128u16 {
            base.insert(i.to_be_bytes().to_vec(), vec![i as u8; 1024].into());
        }
        let mut next = base.clone();
        assert!(base.ptr_eq(&next));
        let original = serde_json::to_vec(&base).unwrap();
        next.insert(vec![0, 1], vec![9].into());
        assert!(!base.ptr_eq(&next));
        assert_eq!(serde_json::to_vec(&base).unwrap(), original);
        assert!(base[&vec![0, 2]].ptr_eq(&next[&vec![0, 2]]));
        let (base_key, _) = base.tree.get_key_value(&vec![0, 2]).unwrap();
        let (next_key, _) = next.tree.get_key_value(&vec![0, 2]).unwrap();
        assert_eq!(base_key.as_ptr(), next_key.as_ptr());
        assert_eq!(base.keys().count(), 128);
        assert_eq!(next.values().count(), 128);
        check(&base);
        check(&next);
    }
    #[test]
    fn retain_preserves_order_cache_base_and_panic_rollback() {
        let mut map = SharedMap::default();
        for i in 0..16 {
            map.insert(vec![i], vec![i].into());
        }
        let base = map.clone();
        map.retain(|key, _| key[0] % 2 == 0);
        assert_eq!(map.len(), 8);
        check(&map);
        check(&base);
        assert_eq!(base.len(), 16);
        let before = map.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            map.retain(|key, _| {
                assert!(key[0] < 4, "public injected panic");
                false
            })
        }));
        assert!(result.is_err());
        assert!(map.ptr_eq(&before));
        check(&map);
    }
    #[test]
    fn fallible_builder_rejects_duplicate_instead_of_last_value_wins() {
        assert!(SharedMap::try_from_iter(vec![(vec![1], vec![2]), (vec![1], vec![3])]).is_err());
        let map = SharedMap::try_from_iter(vec![(vec![2], vec![3]), (vec![1], vec![4])]).unwrap();
        assert_eq!(
            map.keys().cloned().collect::<Vec<_>>(),
            vec![vec![1], vec![2]]
        );
        check(&map);
    }
    #[test]
    fn cache_overflow_is_none_without_allocating_large_data() {
        let mut map = SharedMap {
            json_array_bound: Some(usize::MAX),
            ..Default::default()
        };
        map.insert(vec![1], vec![1].into());
        assert_eq!(map.json_array_bound(), None);
        map.clear();
        check(&map);
    }
    #[test]
    fn limit_checks_match_the_exact_size_at_every_boundary() {
        // Small digits make the exact size far below the bound.
        let mut map = SharedMap::default();
        for i in 0..8u8 {
            map.insert(vec![i], vec![i % 10; 64].into());
        }
        let exact = map.json_array_len().unwrap();
        let bound = map.json_array_bound().unwrap();
        assert!(exact < bound);
        for fixed in [0, 7] {
            for limit in [fixed + exact - 1, fixed + exact, fixed + exact + 1, fixed + bound - 1, fixed + bound, fixed + bound + 1] {
                let fits = fixed + exact <= limit;
                let within = map.json_array_len_within(fixed, limit);
                assert_eq!(within.is_some(), fits, "fixed {fixed} limit {limit}");
                if let Some(size) = within {
                    assert!(fixed + exact <= size && size <= limit);
                }
            }
        }
        assert_eq!(map.json_array_len_within(usize::MAX, usize::MAX), None);
        assert_eq!(SharedMap::default().json_array_len_within(0, 2), Some(2));
        assert_eq!(SharedMap::default().json_array_len_within(0, 1), None);
    }
    #[test]
    fn builder_fits_switches_to_exact_once_and_keeps_it() {
        let keys: Vec<Vec<u8>> = (0..32u8).map(|i| vec![i]).collect();
        for limit in 0..2400usize {
            let mut builder = SharedMap::sorted_builder();
            let mut reference = SharedMap::default();
            for (i, key) in keys.iter().enumerate() {
                let value = vec![(i % 3) as u8 * 100; i % 7 + 20];
                builder.push(key, &value).unwrap();
                reference.insert(key.clone(), value.into());
                let fixed = 5;
                let exact = reference.json_array_len().unwrap();
                assert_eq!(builder.fits(fixed, limit), fixed + exact <= limit, "limit {limit} at {i}");
                if let Some(cached) = builder.map.exact.get() {
                    assert_eq!(*cached, Some(exact));
                }
            }
        }
    }
    #[test]
    fn exact_size_is_counted_once_then_kept_by_insert_and_remove() {
        let mut map = SharedMap::default();
        for i in 0..64u8 {
            map.insert(vec![i], vec![i % 10; 100].into());
        }
        let before = EXACT_COUNTS.with(|n| n.get());
        let exact = map.json_array_len().unwrap();
        let limit = exact;
        assert!(map.json_array_bound().unwrap() > limit);
        assert!(map.json_array_len_within(0, limit).is_some());
        assert!(map.json_array_len_within(0, limit - 1).is_none());
        let mut copy = map.clone();
        for i in 0..64u8 {
            copy.insert(vec![i], vec![255; usize::from(i)].into());
            copy.insert(vec![200, i], vec![7].into());
            copy.remove(&[i][..]);
            assert_eq!(copy.json_array_len(), Some(serde_json::to_vec(&copy).unwrap().len()));
        }
        assert_eq!(EXACT_COUNTS.with(|n| n.get()), before + 1);
        check(&map);
    }
}

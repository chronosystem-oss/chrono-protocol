/*
 * chrono-protocol
 * partition.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/13.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Device state in parts: the core (identity, signing key, sealed-mailbox keys,
//! pins, selected group, revision), the KeyPackage inventory, and one part per
//! group. A host stores the parts separately and passes only those an operation
//! needs, so one message does not read and rewrite every conversation's secrets.
//!
//! Every storage key is assigned an owner from its label; an unknown label, and
//! the labels SafeTap never writes (`EncryptionKeyPair`, `Psk`), fail closed.
//! A part never moves between owners: an operation that would write the
//! inventory or an existing group that was not passed in is refused, so a host
//! cannot overwrite a part it did not load. Never log these buffers.
use super::{compact_snapshot, Error, Result, Snapshot, MAX_SNAPSHOT};
use openmls_memory_storage::{SharedMap, SharedValue};
use std::collections::{BTreeMap, BTreeSet};
use zeroize::Zeroizing;

/// Container of parts, as passed to and returned by the separate FFI entry.
pub const CONTAINER_MAGIC: &[u8; 8] = b"STMLSPT1";
/// One part's storage entries (inventory or group).
const ENTRIES_MAGIC: &[u8; 8] = b"STMLSK01";

const PAST_EPOCHS_LABEL: &[u8] = b"SafeTapPastEpochs";
const SEALED_KEY_LABEL: &[u8] = b"SafeTapSealedKey";
const SIGNATURE_KEY_PAIR_LABEL: &[u8] = b"SignatureKeyPair";
const KEY_PACKAGE_LABEL: &[u8] = b"KeyPackage";
/// Labels whose key starts with `serde_json(GroupId)` (`QueuedProposal`: `[GroupId, ref]`).
const GROUP_LABELS: &[&[u8]] = &[
    b"Tree",
    b"GroupContext",
    b"InterimTranscriptHash",
    b"ConfirmationTag",
    b"MlsGroupJoinConfig",
    b"GroupState",
    b"OwnLeafNodeIndex",
    b"OwnLeafNodes",
    b"EpochSecrets",
    b"EpochKeyPairs",
    b"MessageSecrets",
    b"ResumptionPsk",
    b"ProposalQueueRefs",
    b"QueuedProposal",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    Core,
    KeyPackages,
    Group(Vec<u8>),
}

fn json_group_id(value: &serde_json::Value) -> Option<Vec<u8>> {
    let bytes = value.get("value")?.get("vec")?.as_array()?;
    let id: Option<Vec<u8>> = bytes
        .iter()
        .map(|b| b.as_u64().and_then(|n| u8::try_from(n).ok()))
        .collect();
    id.filter(|id| !id.is_empty())
}

/// The owner of one storage key. Fails closed on anything unrecognised.
pub(crate) fn classify(key: &[u8]) -> Result<Owner> {
    if let Some(rest) = key.strip_prefix(PAST_EPOCHS_LABEL) {
        return if rest.is_empty() {
            Err(Error::StateUnavailable)
        } else {
            Ok(Owner::Group(rest.to_vec()))
        };
    }
    if key.starts_with(SEALED_KEY_LABEL) {
        return Ok(Owner::Core);
    }
    // Versioned openmls keys: label ‖ serde_json(key) ‖ version (2 bytes).
    let versioned = |label: &[u8]| -> Option<&[u8]> {
        let rest = key.strip_prefix(label)?;
        let body = rest.get(..rest.len().checked_sub(2)?)?;
        matches!(body.first(), Some(b'{' | b'[' | b'"' | b'0'..=b'9')).then_some(body)
    };
    if versioned(SIGNATURE_KEY_PAIR_LABEL).is_some() {
        return Ok(Owner::Core);
    }
    if versioned(KEY_PACKAGE_LABEL).is_some() {
        return Ok(Owner::KeyPackages);
    }
    for label in GROUP_LABELS {
        let Some(body) = versioned(label) else {
            continue;
        };
        // Only the first JSON value names the group (EpochKeyPairs appends more).
        let first = serde_json::Deserializer::from_slice(body)
            .into_iter::<serde_json::Value>()
            .next()
            .ok_or(Error::StateUnavailable)?
            .map_err(|_| Error::StateUnavailable)?;
        let group = if *label == b"QueuedProposal".as_slice() {
            first
                .as_array()
                .and_then(|pair| pair.first())
                .and_then(json_group_id)
        } else {
            json_group_id(&first)
        };
        return group.map(Owner::Group).ok_or(Error::StateUnavailable);
    }
    Err(Error::StateUnavailable)
}

fn encode_entries(entries: &[(&Vec<u8>, &SharedValue)]) -> Result<Zeroizing<Vec<u8>>> {
    let mut length: usize = 12;
    for (key, value) in entries {
        length = length
            .checked_add(8)
            .and_then(|n| n.checked_add(key.len()))
            .and_then(|n| n.checked_add(value.len()))
            .filter(|n| *n <= MAX_SNAPSHOT)
            .ok_or(Error::InvalidInput)?;
    }
    let mut out = Zeroizing::new(Vec::with_capacity(length));
    out.extend_from_slice(ENTRIES_MAGIC);
    out.extend_from_slice(
        &u32::try_from(entries.len())
            .map_err(|_| Error::InvalidInput)?
            .to_be_bytes(),
    );
    for (key, value) in entries {
        out.extend_from_slice(
            &u32::try_from(key.len())
                .map_err(|_| Error::InvalidInput)?
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &u32::try_from(value.len())
                .map_err(|_| Error::InvalidInput)?
                .to_be_bytes(),
        );
        out.extend_from_slice(key);
        out.extend_from_slice(value);
    }
    Ok(out)
}

struct Reader<'a> {
    input: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.at.checked_add(n).ok_or(Error::InvalidInput)?;
        let out = self.input.get(self.at..end).ok_or(Error::InvalidInput)?;
        self.at = end;
        Ok(out)
    }
    fn u32(&mut self) -> Result<usize> {
        let bytes: [u8; 4] = self.take(4)?.try_into().map_err(|_| Error::InvalidInput)?;
        usize::try_from(u32::from_be_bytes(bytes)).map_err(|_| Error::InvalidInput)
    }
    fn u8(&mut self) -> Result<u8> {
        let [byte] = self.take(1)? else {
            // Unreachable: `take(1)` returns exactly one byte or an error.
            return Err(Error::InvalidInput);
        };
        Ok(*byte)
    }
    fn bytes(&mut self) -> Result<&'a [u8]> {
        let n = self.u32()?;
        self.take(n)
    }
    fn end(&self) -> Result<()> {
        if self.at == self.input.len() {
            Ok(())
        } else {
            Err(Error::InvalidInput)
        }
    }
}

/// Decodes one part and checks that every key belongs to `expected`.
fn decode_entries(input: &[u8], expected: &Owner) -> Result<Vec<(Vec<u8>, SharedValue)>> {
    let mut reader = Reader { input, at: 0 };
    if reader.take(8)? != ENTRIES_MAGIC {
        return Err(Error::InvalidInput);
    }
    let count = reader.u32()?;
    if count > input.len() / 8 {
        return Err(Error::InvalidInput);
    }
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let key_len = reader.u32()?;
        let value_len = reader.u32()?;
        let key = reader.take(key_len)?.to_vec();
        let value = reader.take(value_len)?;
        if classify(&key)? != *expected {
            return Err(Error::InvalidInput);
        }
        entries.push((key, value.to_vec().into()));
    }
    reader.end()?;
    Ok(entries)
}

/// Which parts an evaluation was given; decides what its output may contain.
#[derive(Clone, Debug)]
pub struct PartsShape {
    key_packages: bool,
    groups: BTreeSet<Vec<u8>>,
    /// Groups pinned before the operation (passed or not).
    pinned: BTreeSet<Vec<u8>>,
}

impl PartsShape {
    pub fn has_key_packages(&self) -> bool {
        self.key_packages
    }
    pub fn has_group(&self, group_id: &[u8]) -> bool {
        self.groups.contains(group_id)
    }
    /// Every pinned group was passed (for whole-inventory reads such as `inspect_groups`).
    pub fn has_all_groups(&self) -> bool {
        self.pinned.is_subset(&self.groups)
    }
}

fn pinned_groups(state: &Snapshot) -> BTreeSet<Vec<u8>> {
    state
        .known_groups
        .iter()
        .map(|pin| pin.group_id.clone())
        .chain(state.rosters.iter().map(|pin| pin.group_id.clone()))
        .collect()
}

fn core_snapshot(
    state: &Snapshot,
    core: Vec<(Vec<u8>, SharedValue)>,
) -> Result<Zeroizing<Vec<u8>>> {
    let mut metadata = state.clone();
    metadata.kv = SharedMap::try_from_iter(core).map_err(|_| Error::InvalidInput)?;
    Ok(Zeroizing::new(compact_snapshot::encode(&metadata)?))
}

/// Writes a container: core, optional inventory, groups, deleted group ids.
fn encode_container(
    core: &[u8],
    key_packages: Option<&[u8]>,
    groups: &BTreeMap<Vec<u8>, Zeroizing<Vec<u8>>>,
    deleted: &BTreeSet<Vec<u8>>,
) -> Result<Vec<u8>> {
    // One allocation of the exact length: a growing buffer would free earlier copies of secrets unwiped.
    let mut length: usize = 8 + 4 + core.len() + 1 + 4 + 4;
    if let Some(bytes) = key_packages {
        length = length
            .checked_add(4 + bytes.len())
            .ok_or(Error::InvalidInput)?;
    }
    for (id, bytes) in groups {
        length = length
            .checked_add(8 + id.len() + bytes.len())
            .ok_or(Error::InvalidInput)?;
    }
    for id in deleted {
        length = length
            .checked_add(4 + id.len())
            .ok_or(Error::InvalidInput)?;
    }
    let mut out = Zeroizing::new(Vec::with_capacity(length));
    let put = |out: &mut Vec<u8>, bytes: &[u8]| -> Result<()> {
        out.extend_from_slice(
            &u32::try_from(bytes.len())
                .map_err(|_| Error::InvalidInput)?
                .to_be_bytes(),
        );
        out.extend_from_slice(bytes);
        Ok(())
    };
    out.extend_from_slice(CONTAINER_MAGIC);
    put(&mut out, core)?;
    match key_packages {
        Some(bytes) => {
            out.push(1);
            put(&mut out, bytes)?;
        }
        None => out.push(0),
    }
    out.extend_from_slice(
        &u32::try_from(groups.len())
            .map_err(|_| Error::InvalidInput)?
            .to_be_bytes(),
    );
    for (id, bytes) in groups {
        put(&mut out, id)?;
        put(&mut out, bytes)?;
    }
    out.extend_from_slice(
        &u32::try_from(deleted.len())
            .map_err(|_| Error::InvalidInput)?
            .to_be_bytes(),
    );
    for id in deleted {
        put(&mut out, id)?;
    }
    if out.len() != length || out.capacity() != length {
        return Err(Error::InvalidInput);
    }
    Ok(std::mem::take(&mut *out))
}

pub fn is_container(bytes: &[u8]) -> bool {
    bytes.starts_with(CONTAINER_MAGIC)
}

/// Splits a whole state into a container with every part (migration and
/// freshly bootstrapped states). Nothing is deleted.
pub fn split_all(state: &Snapshot) -> Result<Vec<u8>> {
    let shape = PartsShape {
        key_packages: true,
        groups: pinned_groups(state),
        pinned: pinned_groups(state),
    };
    split_output(state, &shape)
}

/// Splits an evaluation's next state by owner. Refuses output that touches the
/// inventory or an existing group that was not passed in.
pub fn split_output(next: &Snapshot, shape: &PartsShape) -> Result<Vec<u8>> {
    let mut core = Vec::new();
    let mut inventory: Vec<(&Vec<u8>, &SharedValue)> = Vec::new();
    let mut groups: BTreeMap<Vec<u8>, Vec<(&Vec<u8>, &SharedValue)>> = BTreeMap::new();
    for (key, value) in next.kv.iter() {
        match classify(key)? {
            Owner::Core => core.push((key.clone(), value.clone())),
            Owner::KeyPackages => {
                if !shape.key_packages {
                    return Err(Error::InvalidInput);
                }
                inventory.push((key, value));
            }
            Owner::Group(id) => {
                if !shape.groups.contains(&id) && shape.pinned.contains(&id) {
                    return Err(Error::InvalidInput);
                }
                groups.entry(id).or_default().push((key, value));
            }
        }
    }
    let now_pinned = pinned_groups(next);
    let mut orphans = Vec::new();
    for (id, entries) in &groups {
        if now_pinned.contains(id) {
            continue;
        }
        // Earlier versions kept a deleted group's past-epoch record (epoch numbers and
        // times, no secrets). Such a leftover alone is dropped; anything else of a group
        // that is not pinned would be unreachable for the host, so it fails closed.
        if entries
            .iter()
            .all(|(key, _)| key.starts_with(PAST_EPOCHS_LABEL))
        {
            orphans.push(id.clone());
        } else {
            return Err(Error::StateUnavailable);
        }
    }
    for id in orphans {
        groups.remove(&id);
    }
    let core = core_snapshot(next, core)?;
    let inventory = if shape.key_packages {
        Some(encode_entries(&inventory)?)
    } else {
        None
    };
    let mut encoded = BTreeMap::new();
    for (id, entries) in &groups {
        encoded.insert(id.clone(), encode_entries(entries)?);
    }
    let deleted: BTreeSet<Vec<u8>> = shape
        .groups
        .iter()
        .filter(|id| !groups.contains_key(*id))
        .cloned()
        .collect();
    encode_container(
        &core,
        inventory.as_deref().map(|v| v.as_slice()),
        &encoded,
        &deleted,
    )
}

/// Assembles a partial state from a container passed in by the host.
pub fn assemble(container: &[u8]) -> Result<(Snapshot, PartsShape)> {
    if container.len() > MAX_SNAPSHOT.saturating_mul(2) {
        return Err(Error::InvalidInput);
    }
    let mut reader = Reader {
        input: container,
        at: 0,
    };
    if reader.take(8)? != CONTAINER_MAGIC {
        return Err(Error::InvalidInput);
    }
    let core = reader.bytes()?;
    let mut state = compact_snapshot::decode_unvalidated(core)?;
    for (key, _) in state.kv.iter() {
        if classify(key)? != Owner::Core {
            return Err(Error::InvalidInput);
        }
    }
    let pinned = pinned_groups(&state);
    let mut kv = state.kv.clone();
    let key_packages = match reader.u8()? {
        0 => false,
        1 => {
            for (key, value) in decode_entries(reader.bytes()?, &Owner::KeyPackages)? {
                if kv.insert(key, value).is_some() {
                    return Err(Error::InvalidInput);
                }
            }
            true
        }
        _ => return Err(Error::InvalidInput),
    };
    let count = reader.u32()?;
    if count > crate::MAX_CONVERSATIONS {
        return Err(Error::InvalidInput);
    }
    let mut groups = BTreeSet::new();
    for _ in 0..count {
        let id = reader.bytes()?.to_vec();
        if !pinned.contains(&id) || !groups.insert(id.clone()) {
            return Err(Error::InvalidInput);
        }
        let entries = decode_entries(reader.bytes()?, &Owner::Group(id))?;
        // A pinned group always has state; an empty part would read as a deletion on output.
        if entries.is_empty() {
            return Err(Error::InvalidInput);
        }
        for (key, value) in entries {
            if kv.insert(key, value).is_some() {
                return Err(Error::InvalidInput);
            }
        }
    }
    if reader.u32()? != 0 {
        return Err(Error::InvalidInput); // deletions are output only
    }
    reader.end()?;
    state.kv = kv;
    state.partial_parts = true;
    let load_selected = state
        .group_id
        .as_ref()
        .is_some_and(|id| groups.contains(id));
    let state = state.validate_decoded_loading(load_selected)?;
    state.validate_encoded_size()?;
    Ok((
        state,
        PartsShape {
            key_packages,
            groups,
            pinned,
        },
    ))
}

/// One part of a returned container, for hosts written in Rust and for tests.
pub struct ContainerParts {
    pub core: Zeroizing<Vec<u8>>,
    pub key_packages: Option<Zeroizing<Vec<u8>>>,
    pub groups: Vec<(Vec<u8>, Zeroizing<Vec<u8>>)>,
    pub deleted: Vec<Vec<u8>>,
}

/// Reads a container's parts without assembling them.
pub fn read_container(container: &[u8]) -> Result<ContainerParts> {
    let mut reader = Reader {
        input: container,
        at: 0,
    };
    if reader.take(8)? != CONTAINER_MAGIC {
        return Err(Error::InvalidInput);
    }
    let core = Zeroizing::new(reader.bytes()?.to_vec());
    let key_packages = match reader.u8()? {
        0 => None,
        1 => Some(Zeroizing::new(reader.bytes()?.to_vec())),
        _ => return Err(Error::InvalidInput),
    };
    let mut groups = Vec::new();
    for _ in 0..reader.u32()? {
        let id = reader.bytes()?.to_vec();
        groups.push((id, Zeroizing::new(reader.bytes()?.to_vec())));
    }
    let mut deleted = Vec::new();
    for _ in 0..reader.u32()? {
        deleted.push(reader.bytes()?.to_vec());
    }
    reader.end()?;
    Ok(ContainerParts {
        core,
        key_packages,
        groups,
        deleted,
    })
}

/// Builds an input container from stored parts (hosts and tests).
pub fn write_container(
    core: &[u8],
    key_packages: Option<&[u8]>,
    groups: &[(Vec<u8>, Vec<u8>)],
) -> Result<Vec<u8>> {
    let map: BTreeMap<Vec<u8>, Zeroizing<Vec<u8>>> = groups
        .iter()
        .map(|(id, bytes)| (id.clone(), Zeroizing::new(bytes.clone())))
        .collect();
    if map.len() != groups.len() {
        return Err(Error::InvalidInput);
    }
    encode_container(core, key_packages, &map, &BTreeSet::new())
}

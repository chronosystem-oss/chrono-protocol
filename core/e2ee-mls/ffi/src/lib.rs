/*
 * chrono-protocol
 * lib.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Unauthenticated, unaudited, synchronous feasibility ABI. No host DB commit.
//! Caller must atomically save returned state/history/outbox before dispatch.
#![deny(unsafe_op_in_unsafe_fn)]

mod account;
mod evaluated;
mod limits;
mod operation;
mod roster;
mod stateless;

use chrono_protocol_mls::binding::RoutingBinding;
use chrono_protocol_mls::partition;
use chrono_protocol_mls::{Error, Snapshot};
use limits::{MAX_GROUP_ID, MAX_RESULT};
use operation::OperationName;
use serde::{Deserialize, Serialize};
use std::panic::catch_unwind;
use zeroize::{Zeroize, Zeroizing};

thread_local! {
    /// Parts given to the current synchronous separate evaluation .
    static PARTS: std::cell::RefCell<Option<partition::PartsShape>> = const { std::cell::RefCell::new(None) };
}

fn clear_parts() {
    PARTS.with(|parts| *parts.borrow_mut() = None);
}

/// The returned state: a container of the touched parts when parts were passed in,
/// otherwise the whole state in the compact codec.
fn encode_state(next: &Snapshot) -> Result<Vec<u8>, Error> {
    let mut state = PARTS.with(|parts| match parts.borrow().as_ref() {
        Some(shape) => partition::split_output(next, shape),
        None => next.encode_compact_secret(),
    })?;
    // Never hand out a state that the next call would refuse.
    if state.len() > MAX_STATE {
        state.zeroize();
        return Err(Error::InvalidInput);
    }
    Ok(state)
}

/// Operations that read or write the KeyPackage inventory, and those that read
/// every group, refuse a container without those parts instead of answering
/// from a partial view.
fn require_parts(
    operation: OperationName,
    base: &Snapshot,
    shape: &partition::PartsShape,
) -> Result<(), Error> {
    let need = operation.parts_need();
    if (need.key_packages && !shape.has_key_packages())
        || (need.all_groups && !shape.has_all_groups())
        || (need.selected_group
            && !base
                .selected_group_id()
                .is_some_and(|id| shape.has_group(id)))
        || need.refused
    {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

pub use limits::{MAX_REQUEST, MAX_STATE};

/// No allocator capacity crosses the ABI. The allocation is an exact boxed slice.
#[repr(C)]
pub struct StMlsBuffer {
    pub ptr: *mut u8,
    pub len: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    attachments: Option<Vec<chrono_protocol_mls::binding::AttachmentManifest>>,
    control: Option<chrono_protocol_mls::binding::MessageControl>,
    operation: String,
    /// `None`: the key is absent. `Some(None)`: `"state": null`. The separate
    /// entry rejects any `state` key, null included, from this single parse.
    /// Zeroizing while serde still owns it: a later field error drops the
    /// partly built request without running `Drop for Request`.
    #[serde(default, deserialize_with = "deserialize_present_state")]
    state: PresentState,
    identity: Option<Vec<u8>>,
    group_id: Option<Vec<u8>>,
    peer_identity: Option<Vec<u8>>,
    key_package: Option<Vec<u8>>,
    welcome: Option<Vec<u8>>,
    #[serde(
        default,
        deserialize_with = "chrono_protocol_mls::binding::secret_bytes::deserialize_option"
    )]
    body: Option<Vec<u8>>,
    wire: Option<Vec<u8>>,
    public_key: Option<Vec<u8>>,
    binding: Option<RoutingBinding>,
    export: Option<ExportRequest>,
    roster: Option<Vec<RosterMemberIn>>,
}

/// One member for the `roster_*` operations: pinned credential and signature
/// key, plus the KeyPackage only when adding the member (`roster_open`/`roster_add`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RosterMemberIn {
    identity: Vec<u8>,
    public_key: Vec<u8>,
    key_package: Option<Vec<u8>>,
}

impl Drop for RosterMemberIn {
    fn drop(&mut self) {
        if let Some(bytes) = self.key_package.as_mut() {
            bytes.zeroize();
        }
    }
}

#[derive(Serialize)]
struct RosterMemberOut {
    identity: Vec<u8>,
    public_key: Vec<u8>,
}

/// RFC 9420 §8.5 exporter parameters for `group_export_secret`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExportRequest {
    label: String,
    context: Vec<u8>,
    length: usize,
}

impl Drop for ExportRequest {
    fn drop(&mut self) {
        self.context.zeroize();
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        if let Some(Some(state)) = &mut self.state {
            state.zeroize();
        }
        for value in [
            &mut self.identity,
            &mut self.group_id,
            &mut self.peer_identity,
            &mut self.key_package,
            &mut self.welcome,
            &mut self.body,
            &mut self.wire,
            &mut self.public_key,
        ]
        .into_iter()
        .flatten()
        {
            value.zeroize();
        }
    }
}

#[derive(Default, Serialize)]
struct Response {
    status: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    effective_binding: Option<RoutingBinding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    attachments: Option<Vec<chrono_protocol_mls::binding::AttachmentManifest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    control: Option<chrono_protocol_mls::binding::MessageControl>,
    #[serde(skip_serializing_if = "Option::is_none")]
    state: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wire: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    welcome: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    plaintext: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    epoch: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    authenticator: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    identity: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    public_key: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    signature: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    key_package_ref: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    not_before: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    not_after: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    groups: Option<Vec<chrono_protocol_mls::GroupInspection>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    revision: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    secret: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    members: Option<Vec<RosterMemberOut>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    removed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    key_packages: Option<Vec<chrono_protocol_mls::KeyPackageInspection>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    key_version: Option<u64>,
    /// Report tag of a received text message.
    #[serde(skip_serializing_if = "Option::is_none")]
    report_nonce: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    report_signature: Option<Vec<u8>>,
}

impl Drop for Response {
    fn drop(&mut self) {
        for value in [
            &mut self.state,
            &mut self.wire,
            &mut self.welcome,
            &mut self.plaintext,
            &mut self.authenticator,
            &mut self.identity,
            &mut self.public_key,
            &mut self.signature,
            &mut self.key_package_ref,
            &mut self.secret,
        ]
        .into_iter()
        .flatten()
        {
            value.zeroize();
        }
    }
}

fn status(error: Error) -> u32 {
    match error {
        Error::InvalidInput => 1,
        Error::StateUnavailable => 2,
        Error::CryptoRejected => 3,
        Error::UnexpectedMembers => 4,
        Error::UnsupportedControl => 5,
        Error::RevisionConflict => 6,
        Error::InjectedCommitFailure => 7,
    }
}

fn failure(code: u32) -> Response {
    Response {
        status: code,
        attachments: None,
        control: None,
        state: None,
        wire: None,
        welcome: None,
        plaintext: None,
        epoch: None,
        authenticator: None,
        identity: None,
        public_key: None,
        signature: None,
        key_package_ref: None,
        not_before: None,
        not_after: None,
        groups: None,
        revision: None,
        effective_binding: None,
        secret: None,
        members: None,
        removed: None,
        key_packages: None,
        key_version: None,
        report_nonce: None,
        report_signature: None,
    }
}

fn take(field: &mut Option<Vec<u8>>, limit: usize, nonempty: bool) -> Result<Vec<u8>, Error> {
    let mut value = field.take().ok_or(Error::InvalidInput)?;
    if value.len() > limit || (nonempty && value.is_empty()) {
        value.zeroize();
        return Err(Error::InvalidInput);
    }
    Ok(value)
}

/// Legacy JSON already owns these bytes. Zeroizing moves that allocation into
/// an unwind-safe guard; the binary sidecar never constructs this owner.
struct OwnedEncodedState(Vec<u8>);
impl OwnedEncodedState {
    fn as_slice(&self) -> &[u8] {
        self.0.as_slice()
    }
}
impl Zeroize for OwnedEncodedState {
    fn zeroize(&mut self) {
        #[cfg(test)]
        let original_len = self.0.len();
        self.0.zeroize();
        #[cfg(test)]
        decode_probe::owned_zeroized(original_len, self.0.is_empty());
    }
}

/// The request's `state` key: absent, null, or wiped-on-drop bytes.
type PresentState = Option<Option<Zeroizing<Vec<u8>>>>;

// Any present `state` key becomes `Some`, so absence and null stay distinct.
fn deserialize_present_state<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<PresentState, D::Error> {
    chrono_protocol_mls::binding::secret_bytes::deserialize_option(deserializer)
        .map(|state| Some(state.map(Zeroizing::new)))
}

fn validate_fields(
    request: &Request,
    operation: OperationName,
    borrowed_state_present: bool,
) -> Result<(), Error> {
    let inline_state = matches!(request.state, Some(Some(_)));
    if inline_state && borrowed_state_present {
        return Err(Error::InvalidInput);
    }
    if operation.takes_attachments() != request.attachments.is_some()
        || operation.takes_control() != request.control.is_some()
        || operation.takes_export() != request.export.is_some()
        || operation.takes_roster() != request.roster.is_some()
    {
        return Err(Error::InvalidInput);
    }
    // In `operation::Field` order.
    let present: operation::Presence = [
        inline_state || borrowed_state_present,
        request.identity.is_some(),
        request.group_id.is_some(),
        request.peer_identity.is_some(),
        request.key_package.is_some(),
        request.welcome.is_some(),
        request.body.is_some(),
        request.wire.is_some(),
        request.public_key.is_some(),
        request.binding.is_some(),
    ];
    if present != operation.fields() {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn process(request: Request) -> Result<Response, Error> {
    process_with_state(request, None)
}

/// Decodes the request's state (owned JSON bytes or the borrowed sidecar). A parts
/// container is accepted on the separate entry only and must hold what the
/// operation needs.
fn decode_state(
    request: &mut Request,
    operation: OperationName,
    borrowed_state: Option<&[u8]>,
) -> Result<Snapshot, Error> {
    let owned_state = request
        .state
        .take()
        .flatten()
        .map(|mut bytes| Zeroizing::new(OwnedEncodedState(std::mem::take(&mut *bytes))));
    let decoded = (|| {
        let encoded = borrowed_state
            .or_else(|| owned_state.as_ref().map(|value| value.as_slice()))
            .ok_or(Error::InvalidInput)?;
        if encoded.is_empty() || encoded.len() > MAX_STATE {
            return Err(Error::InvalidInput);
        }
        #[cfg(test)]
        decode_probe::before_decode(borrowed_state.is_some())?;
        if partition::is_container(encoded) {
            // Parts are accepted on the separate entry only (no JSON copy of secrets).
            if borrowed_state.is_none() {
                return Err(Error::InvalidInput);
            }
            let (state, shape) = partition::assemble(encoded)?;
            require_parts(operation, &state, &shape)?;
            PARTS.with(|parts| *parts.borrow_mut() = Some(shape));
            return Ok(state);
        }
        Snapshot::decode_secret(encoded)
    })();
    // Preserve the old immediate wipe point, also on decoder error/unwind.
    drop(owned_state);
    decoded
}

fn process_with_state(
    mut request: Request,
    borrowed_state: Option<&[u8]>,
) -> Result<Response, Error> {
    let operation = OperationName::parse(&request.operation).ok_or(Error::InvalidInput)?;
    validate_fields(&request, operation, borrowed_state.is_some())?;
    match operation {
        OperationName::Stateless(name) => stateless::run(name, &mut request),
        OperationName::Account(name) => {
            let base = decode_state(&mut request, operation, borrowed_state)?;
            account::run(name, &base, &mut request, borrowed_state.is_some())
        }
        OperationName::Roster(name) => {
            let base = decode_state(&mut request, operation, borrowed_state)?;
            roster::run(name, &base, &mut request)
        }
        OperationName::Evaluated(name) => {
            let base = decode_state(&mut request, operation, borrowed_state)?;
            evaluated::run(name, &base, &mut request, None)
        }
        OperationName::InGroup(name) => {
            let base = decode_state(&mut request, operation, borrowed_state)?;
            let group = take(&mut request.group_id, MAX_GROUP_ID, true)?;
            evaluated::run(name.evaluated(), &base, &mut request, Some(group))
        }
    }
}

/// Counts serialized bytes without storing them.
struct ByteCount(usize);
impl std::io::Write for ByteCount {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0 = self
            .0
            .checked_add(bytes.len())
            .ok_or(std::io::ErrorKind::OutOfMemory)?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Serializes in two passes so the response is written once into an allocation of
/// its exact size. A growing buffer would free earlier copies of secrets (exporter
/// output, plaintext, legacy JSON state) without wiping them, and an exact length
/// lets `into_boxed_slice` keep the allocation. Oversized responses are refused
/// before any allocation.
fn encode(response: &Response) -> Vec<u8> {
    try_encode(response).unwrap_or_else(|| b"{\"status\":1}".to_vec())
}

fn try_encode(response: &Response) -> Option<Vec<u8>> {
    let mut count = ByteCount(0);
    if serde_json::to_writer(&mut count, response).is_err() || count.0 > MAX_RESULT {
        return None;
    }
    let mut bytes = Vec::with_capacity(count.0);
    if serde_json::to_writer(&mut bytes, response).is_err() || bytes.len() != count.0 {
        bytes.zeroize();
        return None;
    }
    Some(bytes)
}

fn into_buffer(bytes: Vec<u8>) -> StMlsBuffer {
    let boxed = bytes.into_boxed_slice();
    let len = boxed.len();
    StMlsBuffer {
        ptr: Box::into_raw(boxed).cast::<u8>(),
        len,
    }
}

/// Evaluates UTF-8 JSON without retaining or mutating foreign input.
///
/// # Safety
/// For nonzero accepted length, `input` must identify `len` readable bytes for
/// the whole call. Null/length checks cannot establish foreign-pointer validity.
/// Returned buffer must be freed exactly once by this library's `st_mls_free`.
#[no_mangle]
pub unsafe extern "C" fn st_mls_evaluate(input: *const u8, len: usize) -> StMlsBuffer {
    if input.is_null() || len == 0 || len > MAX_REQUEST || len > isize::MAX as usize {
        return into_buffer(encode(&failure(1)));
    }
    let result = catch_unwind(|| {
        // SAFETY: the caller guarantees readable foreign memory, limits checked above.
        let bytes = unsafe { std::slice::from_raw_parts(input, len) };
        let response = match serde_json::from_slice::<Request>(bytes) {
            Ok(request) => match process(request) {
                Ok(response) => response,
                Err(error) => failure(status(error)),
            },
            Err(_) => failure(1),
        };
        encode(&response)
    });
    // No panic payload or input reaches the C boundary as an error string.
    into_buffer(result.unwrap_or_else(|_| encode(&failure(8))))
}

/// Metadata and local secret state have separate allocations. This avoids the
/// platform JSON-number-array expansion of an entire provider snapshot.
#[repr(C)]
pub struct StMlsEvaluation {
    pub response: StMlsBuffer,
    pub state: StMlsBuffer,
}

/// Same evaluator/crypto/wire as st_mls_evaluate, with a binary snapshot sidecar.
/// Metadata must not contain `state`, even when the sidecar is empty.
///
/// # Safety
/// Both input ranges with accepted nonzero lengths are caller-owned and must
/// stay live, readable and immutable for the whole synchronous call. Do not
/// mutate/free them until return. No input pointer/reference is retained;
/// Snapshot and returned buffers own their data independently after return.
/// Return this complete value exactly once to st_mls_free_separate. Do not free
/// a child buffer separately and then free its parent.
#[no_mangle]
pub unsafe extern "C" fn st_mls_evaluate_separate(
    metadata: *const u8,
    metadata_len: usize,
    state: *const u8,
    state_len: usize,
) -> StMlsEvaluation {
    let rejected = || StMlsEvaluation {
        response: into_buffer(encode(&failure(1))),
        state: into_buffer(Vec::new()),
    };
    if metadata.is_null()
        || metadata_len == 0
        || metadata_len > MAX_REQUEST
        || metadata_len > isize::MAX as usize
        || state_len > MAX_STATE
        || (state_len != 0 && state.is_null())
    {
        return rejected();
    }
    clear_parts();
    let result = catch_unwind(|| {
        // SAFETY: caller guarantees live readable ranges, limits checked above.
        let bytes = unsafe { std::slice::from_raw_parts(metadata, metadata_len) };
        // One parse. `state: None` means the key is absent; a present key,
        // null included, is refused as before.
        let request = serde_json::from_slice::<Request>(bytes).map_err(|_| ());
        let mut response = match request {
            Ok(request) if request.state.is_none() => {
                let borrowed_state = if state_len == 0 {
                    None
                } else {
                    // SAFETY: caller owns this immutable live range for this
                    // synchronous call. No reference reaches Snapshot/Response.
                    Some(unsafe { std::slice::from_raw_parts(state, state_len) })
                };
                match process_with_state(request, borrowed_state) {
                    Ok(value) => value,
                    Err(error) => failure(status(error)),
                }
            }
            _ => failure(1),
        };
        let state = response.state.take().unwrap_or_default();
        (encode(&response), state)
    });
    clear_parts();
    let (response, state) = result.unwrap_or_else(|_| (encode(&failure(8)), Vec::new()));
    StMlsEvaluation {
        response: into_buffer(response),
        state: into_buffer(state),
    }
}

/// A message result owns three allocations. Empty wire/plaintext arrays in
/// response indicate that the corresponding bytes are in payload.
#[repr(C)]
pub struct StMlsMessage {
    pub response: StMlsBuffer,
    pub state: StMlsBuffer,
    pub payload: StMlsBuffer,
}

fn message_request(metadata: &[u8], payload: &[u8]) -> Result<Request, Error> {
    // Require an object and reject embedded payloads and state even when null
    // or escaped. The typed parse below also rejects duplicate fields.
    let fields: std::collections::BTreeMap<String, serde::de::IgnoredAny> =
        serde_json::from_slice(metadata).map_err(|_| Error::InvalidInput)?;
    if fields
        .keys()
        .any(|key| !matches!(key.as_str(), "operation" | "group_id" | "binding"))
    {
        return Err(Error::InvalidInput);
    }
    let mut request: Request = serde_json::from_slice(metadata).map_err(|_| Error::InvalidInput)?;
    match request.operation.as_str() {
        "send" | "send_bound" | "group_send_bound" => request.body = Some(payload.to_vec()),
        "receive" | "receive_bound" | "group_receive_bound" => {
            request.wire = Some(payload.to_vec())
        }
        _ => return Err(Error::InvalidInput),
    }
    Ok(request)
}

fn message_result(mut response: Response) -> StMlsMessage {
    // Keep the field present to distinguish empty plaintext from a Commit.
    let payload = response
        .wire
        .as_mut()
        .or(response.plaintext.as_mut())
        .map(std::mem::take)
        .unwrap_or_default();
    let mut payload = Zeroizing::new(payload);
    let mut state = Zeroizing::new(response.state.take().unwrap_or_default());
    let Some(metadata) = try_encode(&response) else {
        return StMlsMessage {
            response: into_buffer(encode(&failure(1))),
            state: into_buffer(Vec::new()),
            payload: into_buffer(Vec::new()),
        };
    };
    // into_boxed_slice may reallocate a Vec with spare capacity. In that case
    // copy to an exact allocation and erase the original before releasing it.
    let exact = if payload.len() == payload.capacity() {
        std::mem::take(&mut *payload)
    } else {
        payload.to_vec()
    };
    StMlsMessage {
        response: into_buffer(metadata),
        state: into_buffer(std::mem::take(&mut *state)),
        payload: into_buffer(exact),
    }
}

/// Binary body/wire entry point for one MLS text operation. The ordinary
/// evaluator remains responsible for all field, group and binding checks.
///
/// # Safety
/// Each nonempty range must stay readable and immutable until return. Free
/// the complete unchanged result once with st_mls_free_message.
#[no_mangle]
pub unsafe extern "C" fn st_mls_evaluate_message(
    metadata: *const u8,
    metadata_len: usize,
    state: *const u8,
    state_len: usize,
    payload: *const u8,
    payload_len: usize,
) -> StMlsMessage {
    if metadata.is_null()
        || !(1..=MAX_REQUEST).contains(&metadata_len)
        || state.is_null()
        || !(1..=MAX_STATE).contains(&state_len)
        || payload_len > limits::MAX_WIRE
        || (payload_len != 0 && payload.is_null())
    {
        return message_result(failure(1));
    }
    clear_parts();
    let result = catch_unwind(|| {
        // SAFETY: caller owns the bounded live ranges for this call. Never
        // construct a slice from NULL, including the empty message case.
        let metadata = unsafe { std::slice::from_raw_parts(metadata, metadata_len) };
        let state = unsafe { std::slice::from_raw_parts(state, state_len) };
        let payload = if payload_len == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(payload, payload_len) }
        };
        let response = message_request(metadata, payload)
            .and_then(|request| process_with_state(request, Some(state)))
            .unwrap_or_else(|error| failure(status(error)));
        message_result(response)
    });
    clear_parts();
    result.unwrap_or_else(|_| message_result(failure(8)))
}

/// # Safety
/// Pass the original live result exactly once. Do not free its children separately.
#[no_mangle]
pub unsafe extern "C" fn st_mls_free_message(value: StMlsMessage) {
    // SAFETY: each allocation is an unchanged buffer from this library.
    unsafe {
        st_mls_free(value.response);
        st_mls_free(value.state);
        st_mls_free(value.payload);
    }
}

/// Wipes/releases both original allocations from st_mls_evaluate_separate.
///
/// # Safety
/// Evaluation must be the original live result, returned once without changes.
#[no_mangle]
pub unsafe extern "C" fn st_mls_free_separate(value: StMlsEvaluation) {
    // SAFETY: caller promises both children are the original live allocations.
    unsafe {
        st_mls_free(value.response);
        st_mls_free(value.state);
    }
}

/// Zeroizes and releases an exact buffer returned by this loaded library.
///
/// # Safety
/// Except null/zero, this must be the original live pointer/length, called once,
/// with no other threads reading or writing the buffer. Arbitrary pointers,
/// modified lengths and double frees cannot be validated by this function.
#[no_mangle]
pub unsafe extern "C" fn st_mls_free(buffer: StMlsBuffer) {
    if buffer.ptr.is_null() {
        return;
    }
    // SAFETY: output was allocated with Box<[u8]> and caller returns it unchanged.
    let mut boxed =
        unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(buffer.ptr, buffer.len)) };
    // SAFETY: all u128 bit patterns are valid. The three disjoint slices
    // cover the entire allocation, even for an unaligned or empty buffer.
    let (head, words, tail) = unsafe { boxed.align_to_mut::<u128>() };
    head.zeroize();
    words.zeroize();
    tail.zeroize();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn call(value: Value) -> Value {
        let mut request = serde_json::to_vec(&value).unwrap();
        // SAFETY: request's allocation remains valid until evaluate returns.
        let output = unsafe { st_mls_evaluate(request.as_ptr(), request.len()) };
        // SAFETY: output is a live buffer from this same library.
        let result =
            serde_json::from_slice(unsafe { std::slice::from_raw_parts(output.ptr, output.len) })
                .unwrap();
        // SAFETY: no output reference remains; original buffer returned once.
        unsafe { st_mls_free(output) };
        request.zeroize();
        result
    }

    fn state(response: &Value) -> Value {
        assert_eq!(response["status"], 0);
        response["state"].clone()
    }

    /// The two-pass encoder writes the same bytes as `serde_json::to_vec` into one
    /// allocation of exactly that length, so no grown-out copy of a secret is freed.
    #[test]
    fn encode_writes_secrets_once_into_an_exact_allocation() {
        let mut response = failure(0);
        response.secret = Some((0..64).collect());
        response.plaintext = Some(vec![255; 10_000]);
        response.state = Some((0..=255).cycle().take(100_000).collect());
        let bytes = encode(&response);
        assert!(bytes == serde_json::to_vec(&response).unwrap());
        assert!(bytes.capacity() == bytes.len());
        let small = encode(&failure(3));
        assert!(small == br#"{"status":3}"# && small.capacity() == small.len());
    }

    /// Oversized responses are still refused with status 1.
    #[test]
    fn encode_refuses_a_response_over_the_result_limit() {
        let mut response = failure(0);
        // Each 255 encodes as "255," (4 bytes), so this crosses MAX_RESULT.
        response.state = Some(vec![255; MAX_RESULT / 4 + 1]);
        assert!(encode(&response) == br#"{"status":1}"#);
        response.state = Some(vec![255; 1024]);
        assert!(encode(&response).len() > 4096);
    }

    #[test]
    fn null_length_and_budget_rejections_are_safe_status_responses() {
        for len in [0, 1, MAX_REQUEST + 1] {
            // SAFETY: null is explicitly rejected without reading.
            let output = unsafe { st_mls_evaluate(std::ptr::null(), len) };
            // SAFETY: exact live output, then freed exactly once.
            let response: Value = serde_json::from_slice(unsafe {
                std::slice::from_raw_parts(output.ptr, output.len)
            })
            .unwrap();
            assert_eq!(response, json!({"status":1}));
            unsafe { st_mls_free(output) };
        }
        let input = [0_u8];
        // SAFETY: over-budget length is rejected before dereference.
        let output = unsafe { st_mls_evaluate(input.as_ptr(), MAX_REQUEST + 1) };
        unsafe { st_mls_free(output) };
        // SAFETY: null/zero is documented as no-op.
        unsafe {
            st_mls_free(StMlsBuffer {
                ptr: std::ptr::null_mut(),
                len: 0,
            })
        };
    }

    #[test]
    fn strict_request_schema_and_invalid_state_return_no_secret_fields() {
        for value in [
            json!({"operation":"unknown"}),
            json!({"operation":"bootstrap","identity":[1],"unexpected":true}),
            json!({"operation":"bootstrap","identity":[256]}),
            json!({"operation":"bootstrap","identity":[1],"state":[]}),
            json!({"operation":"inspect","state":[0]}),
            json!({"operation":"bootstrap","identity":[]}),
        ] {
            assert_eq!(call(value), json!({"status":1}));
        }
    }

    #[test]
    fn abi_two_party_open_send_receive_update_and_inspect() {
        let a = call(json!({"operation":"bootstrap","identity":[65]}));
        let b = call(json!({"operation":"bootstrap","identity":[66]}));
        let kp = call(json!({"operation":"key_package","state":state(&b)}));
        let opened = call(json!({"operation":"open","state":state(&a),
            "group_id":[71],"peer_identity":[66],"key_package":kp["wire"]}));
        let joined = call(json!({"operation":"join","state":state(&kp),
            "group_id":[71],"peer_identity":[65],"welcome":opened["welcome"]}));
        let merged = call(json!({"operation":"merge","state":state(&opened)}));
        let ai = call(json!({"operation":"inspect","state":state(&merged)}));
        let bi = call(json!({"operation":"inspect","state":state(&joined)}));
        assert_eq!(ai["status"], 0);
        assert_eq!(ai["epoch"], bi["epoch"]);
        assert!(ai["authenticator"] == bi["authenticator"]);
        assert!(ai.get("state").is_none());
        let sent = call(json!({"operation":"send","state":state(&merged),"body":[80,79,67]}));
        let received =
            call(json!({"operation":"receive","state":state(&joined),"wire":sent["wire"]}));
        assert!(received["plaintext"] == json!([80, 79, 67]));
        let update = call(json!({"operation":"update","state":state(&sent)}));
        let remote =
            call(json!({"operation":"receive","state":state(&received),"wire":update["wire"]}));
        let own = call(json!({"operation":"merge","state":state(&update)}));
        let ai = call(json!({"operation":"inspect","state":state(&own)}));
        let bi = call(json!({"operation":"inspect","state":state(&remote)}));
        assert_eq!(ai["status"], 0);
        assert_eq!(bi["status"], 0);
        assert_eq!(ai["epoch"], 2);
        assert!(ai["authenticator"] == bi["authenticator"]);
    }

    #[test]
    fn clear_provisional_commit_preserves_old_epoch() {
        let a = call(json!({"operation":"bootstrap","identity":[65]}));
        let b = call(json!({"operation":"bootstrap","identity":[66]}));
        let kp = call(json!({"operation":"key_package","state":state(&b)}));
        let opened = call(json!({"operation":"open","state":state(&a),
            "group_id":[71],"peer_identity":[66],"key_package":kp["wire"]}));
        let merged = call(json!({"operation":"merge","state":state(&opened)}));
        let updated = call(json!({"operation":"update","state":state(&merged)}));
        // Test harness assumes a definitive server close; ABI itself has no auth proof.
        let cleared = call(json!({"operation":"clear","state":state(&updated)}));
        let inspected = call(json!({"operation":"inspect","state":state(&cleared)}));
        assert_eq!(inspected["status"], 0);
        assert_eq!(inspected["epoch"], 1);
    }
}

#[cfg(test)]
mod decode_probe {
    use std::cell::Cell;
    #[derive(Clone, Copy, Default)]
    pub(super) enum Fault {
        #[default]
        None,
        Interrupt,
        Panic,
    }
    thread_local! {
        static FAULT: Cell<Fault> = const { Cell::new(Fault::None) };
        static BORROWED: Cell<usize> = const { Cell::new(0) };
        static OWNED: Cell<usize> = const { Cell::new(0) };
        static WIPES: Cell<usize> = const { Cell::new(0) };
        static LAST_WIPE: Cell<(usize,bool)> = const { Cell::new((0,false)) };
    }
    pub(super) fn before_decode(borrowed: bool) -> Result<(), super::Error> {
        if borrowed {
            BORROWED.with(|v| v.set(v.get() + 1));
        } else {
            OWNED.with(|v| v.set(v.get() + 1));
        }
        FAULT.with(|v| match v.get() {
            Fault::None => Ok(()),
            Fault::Interrupt => Err(super::Error::InjectedCommitFailure),
            Fault::Panic => panic!("public dummy decode interruption"),
        })
    }
    pub(super) fn owned_zeroized(original_len: usize, empty: bool) {
        // The Vec is still live, after its real zeroize() call and before drop.
        WIPES.with(|v| v.set(v.get() + 1));
        LAST_WIPE.with(|v| v.set((original_len, empty)));
    }
    pub(super) fn counts() -> (usize, usize, usize) {
        (
            BORROWED.with(|v| v.get()),
            OWNED.with(|v| v.get()),
            WIPES.with(|v| v.get()),
        )
    }
    pub(super) fn last_wipe() -> (usize, bool) {
        LAST_WIPE.with(|v| v.get())
    }
    pub(super) fn with_fault<T>(fault: Fault, work: impl FnOnce() -> T) -> T {
        struct Reset(Fault);
        impl Drop for Reset {
            fn drop(&mut self) {
                FAULT.with(|v| v.set(self.0));
            }
        }
        let _reset = Reset(FAULT.with(|v| v.replace(fault)));
        work()
    }
}

#[cfg(test)]
mod borrowed_state_tests {
    use super::*;
    use serde_json::{json, Value};
    fn state() -> Zeroizing<Vec<u8>> {
        Zeroizing::new(
            Snapshot::bootstrap(b"public ABI test identity")
                .unwrap()
                .encode_secret()
                .unwrap(),
        )
    }
    fn separate(metadata: &[u8], state: &[u8]) -> (Value, Zeroizing<Vec<u8>>) {
        // SAFETY: both slices are owned and immutable through the synchronous call.
        let out = unsafe {
            st_mls_evaluate_separate(
                metadata.as_ptr(),
                metadata.len(),
                state.as_ptr(),
                state.len(),
            )
        };
        // SAFETY: output is live and copied before its single parent free.
        let result = serde_json::from_slice(unsafe {
            std::slice::from_raw_parts(out.response.ptr, out.response.len)
        })
        .unwrap();
        let next = Zeroizing::new(
            unsafe { std::slice::from_raw_parts(out.state.ptr, out.state.len) }.to_vec(),
        );
        unsafe { st_mls_free_separate(out) };
        (result, next)
    }
    fn legacy(state: &[u8]) -> Value {
        let input = Zeroizing::new(
            serde_json::to_vec(&json!({"operation":"inspect_groups","state":state})).unwrap(),
        );
        // SAFETY: input is live/immutable, result copied then freed exactly once.
        let out = unsafe { st_mls_evaluate(input.as_ptr(), input.len()) };
        let result =
            serde_json::from_slice(unsafe { std::slice::from_raw_parts(out.ptr, out.len) })
                .unwrap();
        unsafe { st_mls_free(out) };
        result
    }
    #[test]
    fn borrowed_input_is_unchanged_on_success_interrupt_and_panic_with_no_owned_guard() {
        let state = state();
        let before = Zeroizing::new(state.to_vec());
        let metadata = br#"{"operation":"inspect_groups"}"#;
        for (fault, expected) in [
            (decode_probe::Fault::None, 0),
            (decode_probe::Fault::Interrupt, 7),
            (decode_probe::Fault::Panic, 8),
        ] {
            let counts = decode_probe::counts();
            let (response, next) = decode_probe::with_fault(fault, || separate(metadata, &state));
            assert!(response["status"] == expected && next.is_empty());
            if expected != 0 {
                assert!(response.as_object().unwrap().len() == 1);
            }
            assert!(state.as_slice() == before.as_slice());
            let after = decode_probe::counts();
            assert!(after.0 == counts.0 + 1 && after.1 == counts.1 && after.2 == counts.2);
        }
    }
    #[test]
    fn legacy_owned_guard_zeroizes_immediately_on_success_error_and_unwind() {
        fn require_drop<T: zeroize::ZeroizeOnDrop>() {}
        require_drop::<Zeroizing<OwnedEncodedState>>();
        let state = state();
        for (fault, expected) in [
            (decode_probe::Fault::None, 0),
            (decode_probe::Fault::Interrupt, 7),
            (decode_probe::Fault::Panic, 8),
        ] {
            let counts = decode_probe::counts();
            let response = decode_probe::with_fault(fault, || legacy(&state));
            assert!(response["status"] == expected);
            let after = decode_probe::counts();
            assert!(after.1 == counts.1 + 1 && after.2 == counts.2 + 1);
            assert!(decode_probe::last_wipe() == (state.len(), true));
        }
        let before = decode_probe::counts();
        assert!(legacy(b"broken snapshot")["status"] == 1);
        assert!(decode_probe::counts().2 == before.2 + 1);
    }
    #[test]
    fn effective_presence_rejects_double_sources_and_empty_borrow_without_mutating_caller() {
        let state = state();
        let before = Zeroizing::new(state.to_vec());
        let request =
            serde_json::from_value(json!({"operation":"inspect_groups","state":[1]})).unwrap();
        assert!(matches!(
            process_with_state(request, Some(&state)),
            Err(Error::InvalidInput)
        ));
        let request = serde_json::from_value(json!({"operation":"inspect_groups"})).unwrap();
        assert!(matches!(
            process_with_state(request, Some(&[])),
            Err(Error::InvalidInput)
        ));
        let request =
            serde_json::from_value(json!({"operation":"bootstrap","identity":[1]})).unwrap();
        assert!(matches!(
            process_with_state(request, Some(&state)),
            Err(Error::InvalidInput)
        ));
        assert!(state.as_slice() == before.as_slice());
    }
}

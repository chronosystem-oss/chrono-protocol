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

use chrono_protocol_mls::{
    binding::{CredentialBinding, RoutingBinding},
    evaluate_pinned, verify_key_package_metadata,
};
use chrono_protocol_mls::{evaluate, Error, Operation, Snapshot};
use serde::{Deserialize, Serialize};
use std::panic::catch_unwind;
use zeroize::{Zeroize, Zeroizing};
use chrono_protocol_mls::partition;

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
    PARTS.with(|parts| match parts.borrow().as_ref() {
        Some(shape) => partition::split_output(next, shape),
        None => next.encode_compact_secret(),
    })
}

/// Operations that read or write the KeyPackage inventory, and those that read
/// every group, refuse a container without those parts instead of answering
/// from a partial view.
fn require_parts(operation: &str, base: &Snapshot, shape: &partition::PartsShape) -> Result<(), Error> {
    let inventory = matches!(
        operation,
        "key_package" | "join" | "join_pinned" | "inspect_key_packages" | "discard_key_packages" | "roster_join" | "inspect"
    );
    let all_groups = matches!(operation, "inspect_groups" | "inspect");
    let selected = matches!(
        operation,
        "send" | "receive" | "receive_control" | "send_bound" | "send_bound_attachments" | "send_bound_control"
            | "receive_bound" | "merge" | "clear" | "update"
    );
    if (inventory && !shape.has_key_packages())
        || (all_groups && !shape.has_all_groups())
        || (selected && !base.selected_group_id().is_some_and(|id| shape.has_group(id)))
        || operation == "state_split"
    {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

pub const MAX_REQUEST: usize = 128 * 1024 * 1024;
pub const MAX_STATE: usize = 32 * 1024 * 1024;
const MAX_WIRE: usize = 1024 * 1024;
const MAX_RESULT: usize = 160 * 1024 * 1024;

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
    #[serde(default, deserialize_with = "chrono_protocol_mls::binding::secret_bytes::deserialize_option")]
    state: Option<Vec<u8>>,
    identity: Option<Vec<u8>>,
    group_id: Option<Vec<u8>>,
    peer_identity: Option<Vec<u8>>,
    key_package: Option<Vec<u8>>,
    welcome: Option<Vec<u8>>,
    #[serde(default, deserialize_with = "chrono_protocol_mls::binding::secret_bytes::deserialize_option")]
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
        for value in [
            &mut self.state,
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

fn validate_fields(request: &Request, borrowed_state_present: bool) -> Result<(), Error> {
    if request.state.is_some() && borrowed_state_present {
        return Err(Error::InvalidInput);
    }

    if matches!(
        request.operation.as_str(),
        "send_bound_attachments"
            | "send_bound_control"
            | "group_send_bound_attachments"
            | "group_send_bound_control"
    ) != request.attachments.is_some()
        || matches!(
            request.operation.as_str(),
            "send_bound_control" | "group_send_bound_control"
        ) != request.control.is_some()
        || (request.operation == "group_export_secret") != request.export.is_some()
        || matches!(
            request.operation.as_str(),
            "roster_open" | "roster_join" | "roster_add" | "roster_remove" | "roster_receive_control"
        ) != request.roster.is_some()
    {
        return Err(Error::InvalidInput);
    }
    let optional = [
        request.state.is_some() || borrowed_state_present,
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
    let expected = match request.operation.as_str() {
        "bootstrap" | "bootstrap_bound" => [
            false, true, false, false, false, false, false, false, false, false,
        ],
        "open" => [
            true, false, true, true, true, false, false, false, false, false,
        ],
        "join" => [
            true, false, true, true, false, true, false, false, false, false,
        ],
        "open_pinned" => [
            true, false, true, true, true, false, false, false, true, false,
        ],
        "join_pinned" => [
            true, false, true, true, false, true, false, false, true, false,
        ],
        "send"
        | "sign_enrollment"
        | "sign_pairwise_identity"
        | "sign_pairwise_transition"
        | "sign_activation_ownership"
        | "sign_activation_finalize"
        | "sign_key_confirmation"
        | "sign_history_blob_grant"
        | "retire_group"
        | "discard_unopened_group"
        | "discard_key_packages"
        | "open_envelope"
        | "sealed_key_rotate" => [
            true, false, false, false, false, false, true, false, false, false,
        ],
        "key_change_roster" | "verify_key_confirmation" | "safety_number" | "verify_safety_qr"
        | "sealed_key_verify" | "seal_envelope" | "sealed_token_request" | "sealed_token_finalize" => [
            false, false, false, false, false, false, true, false, false, false,
        ],
        "receive" | "receive_control" => [
            true, false, false, false, false, false, false, true, false, false,
        ],
        "wire_routing" => [
            false, false, false, false, false, false, false, true, false, false,
        ],
        "select_group" => [
            true, false, true, false, false, false, false, false, false, false,
        ],
        "send_bound" | "send_bound_attachments" | "send_bound_control" => [
            true, false, false, false, false, false, true, false, false, true,
        ],
        "receive_bound" => [
            true, false, false, false, false, false, false, true, false, true,
        ],
        "group_send_bound" | "group_send_bound_attachments" | "group_send_bound_control" => [
            true, false, true, false, false, false, true, false, false, true,
        ],
        "group_receive_bound" => [
            true, false, true, false, false, false, false, true, false, true,
        ],
        "group_receive_control" => [
            true, false, true, false, false, false, false, true, false, false,
        ],
        "group_update" | "group_merge" | "group_clear" | "group_export_secret" => [
            true, false, true, false, false, false, false, false, false, false,
        ],
        "roster_open" | "roster_add" | "roster_remove" | "roster_update" | "roster_merge"
        | "roster_clear" | "roster_retire" => [
            true, false, true, false, false, false, false, false, false, false,
        ],
        "roster_join" => [
            true, false, true, false, false, true, false, false, false, false,
        ],
        "roster_send" => [
            true, false, true, false, false, false, true, false, false, false,
        ],
        "roster_receive" | "roster_receive_control" => [
            true, false, true, false, false, false, false, true, false, false,
        ],
        "verify_key_package" => [
            false, true, false, false, true, false, false, false, true, false,
        ],
        "key_package" | "merge" | "clear" | "update" | "inspect" | "inspect_groups"
        | "inspect_key_packages" | "public_identity" | "state_split" => [
            true, false, false, false, false, false, false, false, false, false,
        ],
        _ => return Err(Error::InvalidInput),
    };
    if optional != expected {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn process(request: Request) -> Result<Response, Error> {
    process_with_state(request, None)
}

fn process_with_state(
    mut request: Request,
    borrowed_state: Option<&[u8]>,
) -> Result<Response, Error> {
    validate_fields(&request, borrowed_state.is_some())?;
    if request.operation == "bootstrap" || request.operation == "bootstrap_bound" {
        let identity = take(&mut request.identity, 256, true)?;
        if request.operation == "bootstrap_bound" {
            CredentialBinding::decode(&identity)?;
        }
        let state = Snapshot::bootstrap(&identity)?.encode_compact_secret()?;
        return Ok(Response {
            status: 0,
            attachments: None,
            control: None,
            state: Some(state),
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
        });
    }
    if request.operation == "verify_key_package" {
        let verified = verify_key_package_metadata(
            &take(&mut request.key_package, MAX_WIRE, true)?,
            &take(&mut request.identity, 256, true)?,
            &take(&mut request.public_key, 32, true)?,
        )?;
        let mut response = failure(0);
        response.key_package_ref = Some(verified.reference);
        response.not_before = Some(verified.not_before);
        response.not_after = Some(verified.not_after);
        return Ok(response);
    }
    if request.operation == "verify_key_confirmation" {
        let bytes = take(&mut request.body, 4096, true)?;
        let plan =
            serde_json::from_slice::<chrono_protocol_mls::activation::KeyConfirmationVerification>(
                &bytes,
            )
            .map_err(|_| Error::InvalidInput)?;
        chrono_protocol_mls::activation::verify_key_confirmation(&plan)?;
        return Ok(failure(0));
    }
    if request.operation == "safety_number" || request.operation == "verify_safety_qr" {
        // Safety numbers (src/safety_number.rs). No state is read.
        let bytes = take(&mut request.body, 8192, true)?;
        let input =
            serde_json::from_slice::<chrono_protocol_mls::safety_number::SafetyNumberInput>(&bytes)
                .map_err(|_| Error::InvalidInput)?;
        let computed = chrono_protocol_mls::safety_number::compute_default(&input)?;
        let mut response = failure(0);
        if request.operation == "safety_number" {
            response.wire = Some(computed.digits);
            response.authenticator = Some(computed.qr.to_vec());
        } else {
            let scanned = input.scanned.as_deref().ok_or(Error::InvalidInput)?;
            let matched = chrono_protocol_mls::safety_number::verify_scanned(&computed, scanned)?;
            response.wire = Some(vec![u8::from(matched)]);
        }
        return Ok(response);
    }
    if request.operation == "sealed_key_verify" {
        // Sender hiding: envelope keys and envelopes (src/sealed.rs). No state is read.
        let bytes = take(&mut request.body, 16 * 1024, true)?;
        let plan = serde_json::from_slice::<chrono_protocol_mls::sealed::SealedKeyVerification>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        chrono_protocol_mls::sealed::verify_sealed_key(&plan)?;
        return Ok(failure(0));
    }
    if request.operation == "sealed_token_request" {
        // Sender hiding: Privacy Pass tokens (src/sealed_token.rs). No state is read; the blinding
        // inverses come back in `secret` and must stay on the device until finalize.
        let bytes = Zeroizing::new(take(&mut request.body, 16 * 1024, true)?);
        let plan = serde_json::from_slice::<chrono_protocol_mls::sealed_token::TokenRequestPlan>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        let mut issuance =
            chrono_protocol_mls::sealed_token::token_request(&plan.keys, plan.issuer_name.as_bytes(), plan.count)?;
        let mut response = failure(0);
        response.wire = Some(std::mem::take(&mut issuance.requests));
        response.secret = Some(issuance.pending.as_bytes().to_vec());
        return Ok(response);
    }
    if request.operation == "sealed_token_finalize" {
        // The pending secret (≤ 4 + 1 + 2 + 800 + 32 + 1 + 20 × 288 bytes) and 20
        // responses of 256 bytes, as JSON byte arrays, stay below this bound.
        let bytes = Zeroizing::new(take(&mut request.body, 64 * 1024, true)?);
        let mut plan = serde_json::from_slice::<chrono_protocol_mls::sealed_token::TokenFinalizePlan>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        let pending = chrono_protocol_mls::sealed_token::TokenPending::from_bytes(std::mem::take(&mut plan.pending));
        let mut response = failure(0);
        response.wire = Some(chrono_protocol_mls::sealed_token::token_finalize(&pending, &plan.responses)?);
        return Ok(response);
    }
    if request.operation == "wire_routing" {
        // Sender hiding: routing binding of an opened envelope. No state is read;
        // the binding is an unauthenticated hint that receive_bound then authenticates.
        let bytes = take(&mut request.wire, 1024 * 1024, true)?;
        let mut response = failure(0);
        response.effective_binding = Some(chrono_protocol_mls::sealed::wire_routing(&bytes)?);
        return Ok(response);
    }
    if request.operation == "seal_envelope" {
        // A 256 KiB payload as a JSON byte array, plus the 1,216-byte key, stays below this bound.
        let bytes = take(&mut request.body, 2 * 1024 * 1024, true)?;
        let plan = serde_json::from_slice::<chrono_protocol_mls::sealed::SealRequest>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        let mut response = failure(0);
        response.wire = Some(chrono_protocol_mls::sealed::seal_envelope(&plan)?);
        return Ok(response);
    }
    if request.operation == "key_change_roster" {
        let bytes = take(&mut request.body, 4096, true)?;
        let plan = serde_json::from_slice::<chrono_protocol_mls::activation::KeyChangeRoster>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        let mut response = failure(0);
        response.wire = Some(plan.canonical_bytes()?);
        return Ok(response);
    }
    let owned_state = request
        .state
        .take()
        .map(|bytes| Zeroizing::new(OwnedEncodedState(bytes)));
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
            require_parts(&request.operation, &state, &shape)?;
            PARTS.with(|parts| *parts.borrow_mut() = Some(shape));
            return Ok(state);
        }
        Snapshot::decode_secret(encoded)
    })();
    // Preserve the old immediate wipe point, also on decoder error/unwind.
    drop(owned_state);
    let base = decoded?;
    if request.operation == "state_split" {
        // Whole state in (JSON or compact), every part out: migration to parts.
        // Separate entry only, like parts themselves (no JSON copy of every secret).
        if borrowed_state.is_none() {
            return Err(Error::InvalidInput);
        }
        let mut response = failure(0);
        response.state = Some(partition::split_all(&base)?);
        return Ok(response);
    }
    if request.operation == "group_export_secret" {
        let group_id = take(&mut request.group_id, 16, true)?;
        let export = request.export.take().ok_or(Error::InvalidInput)?;
        let (secret, epoch) = chrono_protocol_mls::export_secret_in_group(
            &base,
            &group_id,
            &export.label,
            &export.context,
            export.length,
        )?;
        let mut response = failure(0);
        response.secret = Some(secret);
        response.epoch = Some(epoch);
        return Ok(response);
    }
    if request.operation.starts_with("roster_") {
        return roster(&base, &mut request);
    }
    if request.operation == "inspect_groups" {
        let (revision, groups) = base.inspect_groups()?;
        let mut response = failure(0);
        response.groups = Some(groups);
        response.revision = Some(revision);
        return Ok(response);
    }
    if request.operation == "inspect_key_packages" {
        let (revision, packages) = base.inspect_key_packages()?;
        let mut response = failure(0);
        response.key_packages = Some(packages);
        response.revision = Some(revision);
        return Ok(response);
    }
    if request.operation == "public_identity" {
        let (identity, public_key) = base.public_identity();
        CredentialBinding::decode(identity)?;
        let mut response = failure(0);
        response.identity = Some(identity.to_vec());
        response.public_key = Some(public_key.to_vec());
        return Ok(response);
    }
    if request.operation == "sign_enrollment" {
        let signature = base.sign_enrollment(&take(&mut request.body, 256, true)?)?;
        let mut response = failure(0);
        response.signature = Some(signature);
        return Ok(response);
    }
    if request.operation == "sign_pairwise_identity" {
        let bytes = take(&mut request.body, 4096, true)?;
        let plan =
            serde_json::from_slice::<chrono_protocol_mls::pairwise::PairwiseIdentitySignRequest>(
                &bytes,
            )
            .map_err(|_| Error::InvalidInput)?;
        let mut response = failure(0);
        response.signature = Some(base.sign_pairwise_identity(&plan)?);
        return Ok(response);
    }
    if request.operation == "sign_pairwise_transition" {
        let bytes = take(&mut request.body, 16 * 1024, true)?;
        let plan = serde_json::from_slice::<chrono_protocol_mls::pairwise_transition::PairwiseTransitionSignRequest>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        let mut response = failure(0);
        response.signature = Some(base.sign_pairwise_transition(&plan)?);
        return Ok(response);
    }
    if request.operation == "retire_group" {
        let bytes = take(&mut request.body, 4096, true)?;
        let plan = serde_json::from_slice::<chrono_protocol_mls::GroupRetirementRequest>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        let mut response = failure(0);
        response.state = Some(encode_state(&base.retire_group(&plan)?)?);
        return Ok(response);
    }
    if request.operation == "sealed_key_rotate" {
        // Mailbox access key: the body names this device's
        // mailbox; the access key comes back in `secret` and is not kept in the state.
        let bytes = take(&mut request.body, 1024, true)?;
        let plan = serde_json::from_slice::<chrono_protocol_mls::sealed::SealedKeyRotateRequest>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        let (next, mut publication) = base.rotate_sealed_key(&plan.mailbox_id)?;
        let mut response = failure(0);
        response.state = Some(encode_state(&next)?);
        response.public_key = Some(std::mem::take(&mut publication.public_key));
        response.signature = Some(std::mem::take(&mut publication.signature));
        response.secret = Some(std::mem::take(&mut publication.access_key));
        response.key_version = Some(publication.version);
        return Ok(response);
    }
    if request.operation == "open_envelope" {
        let bytes = take(&mut request.body, 2 * 1024 * 1024, true)?;
        let plan = serde_json::from_slice::<chrono_protocol_mls::sealed::OpenRequest>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        let opened = base.open_envelope(&plan)?;
        let mut response = failure(0);
        response.plaintext = Some(opened.to_vec());
        return Ok(response);
    }
    if request.operation == "discard_key_packages" {
        // 1,024 references of 32 bytes as JSON stay well below this bound.
        let bytes = take(&mut request.body, 256 * 1024, true)?;
        let plan = serde_json::from_slice::<chrono_protocol_mls::KeyPackageDiscardRequest>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        let mut response = failure(0);
        response.state = Some(encode_state(&base.discard_key_packages(&plan)?)?);
        return Ok(response);
    }
    if request.operation == "discard_unopened_group" {
        let bytes = take(&mut request.body, 4096, true)?;
        let plan = serde_json::from_slice::<chrono_protocol_mls::UnopenedGroupDiscardRequest>(&bytes)
            .map_err(|_| Error::InvalidInput)?;
        let mut response = failure(0);
        response.state = Some(encode_state(&base.discard_unopened_group(&plan)?)?);
        return Ok(response);
    }
    if request.operation == "sign_history_blob_grant" {
        let bytes = take(&mut request.body, 4096, true)?;
        let plan =
            serde_json::from_slice::<chrono_protocol_mls::activation::HistoryBlobGrantRequest>(&bytes)
                .map_err(|_| Error::InvalidInput)?;
        let mut response = failure(0);
        response.signature = Some(base.sign_history_blob_grant(&plan)?);
        return Ok(response);
    }
    if request.operation == "sign_key_confirmation" {
        let bytes = take(&mut request.body, 4096, true)?;
        let plan =
            serde_json::from_slice::<chrono_protocol_mls::activation::KeyConfirmationRequest>(&bytes)
                .map_err(|_| Error::InvalidInput)?;
        let mut response = failure(0);
        response.signature = Some(base.sign_key_confirmation(&plan)?);
        return Ok(response);
    }
    if request.operation == "sign_activation_ownership"
        || request.operation == "sign_activation_finalize"
    {
        let bytes = take(&mut request.body, 4096, true)?;
        let signature = if request.operation == "sign_activation_ownership" {
            let plan =
                serde_json::from_slice::<chrono_protocol_mls::activation::OwnershipSignRequest>(&bytes)
                    .map_err(|_| Error::InvalidInput)?;
            base.sign_activation_ownership(&plan)?
        } else {
            let plan =
                serde_json::from_slice::<chrono_protocol_mls::activation::FinalizeSignRequest>(&bytes)
                    .map_err(|_| Error::InvalidInput)?;
            base.sign_activation_finalize(&plan)?
        };
        let mut response = failure(0);
        response.signature = Some(signature);
        return Ok(response);
    }
    if request.operation == "inspect" {
        return Ok(Response {
            status: 0,
            attachments: None,
            control: None,
            state: None,
            wire: None,
            welcome: None,
            plaintext: None,
            epoch: Some(base.epoch()?),
            authenticator: Some(base.epoch_authenticator()?),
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
        });
    }
    let selected_group = if request.operation.starts_with("group_") {
        Some(take(&mut request.group_id, 16, true)?)
    } else {
        None
    };
    // Field validation above only permits the exact group-scoped allowlist.
    let operation_name = request
        .operation
        .strip_prefix("group_")
        .unwrap_or(request.operation.as_str());
    let operation = match operation_name {
        "key_package" => Operation::KeyPackage,
        "open" | "open_pinned" => Operation::Open {
            group_id: take(&mut request.group_id, 256, true)?,
            peer_identity: take(&mut request.peer_identity, 256, true)?,
            key_package: take(&mut request.key_package, MAX_WIRE, true)?,
        },
        "join" | "join_pinned" => Operation::Join {
            group_id: take(&mut request.group_id, 256, true)?,
            peer_identity: take(&mut request.peer_identity, 256, true)?,
            welcome: take(&mut request.welcome, MAX_WIRE, true)?,
        },
        "merge" => Operation::MergeAcceptedCommit,
        "clear" => Operation::ClearClosedCommit,
        "send" => Operation::Send(take(&mut request.body, MAX_WIRE, false)?),
        "receive" => Operation::Receive(take(&mut request.wire, MAX_WIRE, true)?),
        "receive_control" => Operation::ReceiveControl(take(&mut request.wire, MAX_WIRE, true)?),
        "send_bound" => Operation::SendBound {
            binding: request.binding.take().ok_or(Error::InvalidInput)?,
            body: take(&mut request.body, MAX_WIRE, false)?,
        },
        "send_bound_attachments" => Operation::SendBoundAttachments {
            binding: request.binding.take().ok_or(Error::InvalidInput)?,
            body: take(&mut request.body, MAX_WIRE, false)?,
            attachments: request.attachments.take().ok_or(Error::InvalidInput)?,
        },
        "send_bound_control" => Operation::SendBoundControl {
            binding: request.binding.take().ok_or(Error::InvalidInput)?,
            body: take(&mut request.body, 8000, false)?,
            attachments: request.attachments.take().ok_or(Error::InvalidInput)?,
            control: request.control.take().ok_or(Error::InvalidInput)?,
        },
        "receive_bound" => Operation::ReceiveBound {
            binding: request.binding.take().ok_or(Error::InvalidInput)?,
            wire: take(&mut request.wire, MAX_WIRE, true)?,
        },
        "update" => Operation::Update,
        "select_group" => Operation::SelectGroup(take(&mut request.group_id, 16, true)?),
        _ => return Err(Error::InvalidInput),
    };
    let (prepared, effective_binding) = if let Some(group_id) = selected_group.as_deref() {
        let grouped = chrono_protocol_mls::evaluate_in_group(&base, group_id, operation)?;
        (grouped.prepared, grouped.effective_binding)
    } else if request.operation.ends_with("_pinned") {
        (
            evaluate_pinned(&base, operation, &take(&mut request.public_key, 32, true)?)?,
            None,
        )
    } else {
        (evaluate(&base, operation)?, None)
    };
    // Every returned state uses the compact codec (about a third of the JSON
    // size). Readers still accept both validated formats, so JSON states written
    // by earlier versions stay readable and earlier readers accept this output.
    let state = encode_state(&prepared.next)?;
    Ok(Response {
        status: 0,
        attachments: prepared.attachments,
        control: prepared.control,
        state: Some(state),
        wire: prepared.wire,
        welcome: prepared.welcome,
        plaintext: prepared.plaintext,
        epoch: prepared.epoch,
        authenticator: None,
        identity: None,
        public_key: None,
        signature: None,
        key_package_ref: None,
        not_before: None,
        not_after: None,
        groups: None,
        revision: None,
        effective_binding,
        secret: None,
        members: None,
        removed: None,
        key_packages: None,
        key_version: None,
        report_nonce: prepared.report.as_ref().map(|(nonce, _)| nonce.clone()),
        report_signature: prepared.report.as_ref().map(|(_, signature)| signature.clone()),
    })
}

/// Counts serialized bytes without storing them.
struct ByteCount(usize);
impl std::io::Write for ByteCount {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0 = self.0.checked_add(bytes.len()).ok_or(std::io::ErrorKind::OutOfMemory)?;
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
    let mut count = ByteCount(0);
    if serde_json::to_writer(&mut count, response).is_err() || count.0 > MAX_RESULT {
        return b"{\"status\":1}".to_vec();
    }
    let mut bytes = Vec::with_capacity(count.0);
    if serde_json::to_writer(&mut bytes, response).is_err() || bytes.len() != count.0 {
        bytes.zeroize();
        return b"{\"status\":1}".to_vec();
    }
    bytes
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
        let forbidden_state = serde_json::from_slice::<
            std::collections::BTreeMap<String, serde::de::IgnoredAny>,
        >(bytes)
        .map(|fields| fields.contains_key("state"))
        .unwrap_or(true);
        let request = if forbidden_state {
            Err(())
        } else {
            serde_json::from_slice::<Request>(bytes).map_err(|_| ())
        };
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
    boxed.as_mut().zeroize();
}


fn roster_members(request: &mut Request, with_packages: bool) -> Result<Vec<chrono_protocol_mls::roster::RosterInvite>, Error> {
    use chrono_protocol_mls::roster::{RosterInvite, RosterMember, MAX_ROSTER_MEMBERS};
    let list = request.roster.take().ok_or(Error::InvalidInput)?;
    if list.len() >= MAX_ROSTER_MEMBERS {
        return Err(Error::InvalidInput);
    }
    let mut out = Vec::with_capacity(list.len());
    for mut item in list {
        if item.identity.is_empty() || item.identity.len() > 256 || item.public_key.len() != 32
            || item.key_package.is_some() != with_packages
        {
            return Err(Error::InvalidInput);
        }
        let key_package = match item.key_package.take() {
            Some(bytes) if bytes.is_empty() || bytes.len() > MAX_WIRE => return Err(Error::InvalidInput),
            Some(bytes) => bytes,
            None => Vec::new(),
        };
        out.push(RosterInvite {
            member: RosterMember {
                identity: std::mem::take(&mut item.identity),
                signature_public: std::mem::take(&mut item.public_key),
            },
            key_package,
        });
    }
    Ok(out)
}

/// Multi-member group operations (chrono_protocol_mls::roster).
fn roster(base: &Snapshot, request: &mut Request) -> Result<Response, Error> {
    use chrono_protocol_mls::roster as r;
    let group_id = take(&mut request.group_id, 16, true)?;
    let pins = |invites: Vec<r::RosterInvite>| -> Vec<r::RosterMember> {
        invites.iter().map(|invite| invite.member.clone()).collect()
    };
    let prepared = match request.operation.as_str() {
        "roster_open" => r::roster_open(base, &group_id, &roster_members(request, true)?)?,
        "roster_add" => r::roster_add(base, &group_id, &roster_members(request, true)?)?,
        "roster_join" => {
            let expected = pins(roster_members(request, false)?);
            r::roster_join(base, &group_id, &take(&mut request.welcome, MAX_WIRE, true)?, &expected)?
        }
        "roster_remove" => r::roster_remove(base, &group_id, &pins(roster_members(request, false)?))?,
        "roster_receive_control" => {
            let expected = pins(roster_members(request, false)?);
            r::roster_receive_control(base, &group_id, &take(&mut request.wire, MAX_WIRE, true)?, &expected)?
        }
        "roster_update" => r::roster_update(base, &group_id)?,
        "roster_merge" => r::roster_merge(base, &group_id)?,
        "roster_clear" => r::roster_clear(base, &group_id)?,
        "roster_retire" => r::roster_retire(base, &group_id)?,
        "roster_send" => {
            // The plaintext leaves the zeroizing request here; keep it wiped on drop.
            let body = Zeroizing::new(take(&mut request.body, MAX_WIRE, false)?);
            r::roster_send(base, &group_id, &body)?
        }
        "roster_receive" => r::roster_receive(base, &group_id, &take(&mut request.wire, MAX_WIRE, true)?)?,
        _ => return Err(Error::InvalidInput),
    };
    let mut response = failure(0);
    response.state = Some(encode_state(&prepared.prepared.next)?);
    response.wire = prepared.prepared.wire;
    response.welcome = prepared.prepared.welcome;
    response.plaintext = prepared.prepared.plaintext;
    response.epoch = prepared.prepared.epoch;
    response.identity = prepared.sender;
    response.removed = Some(prepared.removed);
    response.members = Some(
        prepared
            .members
            .into_iter()
            .map(|member| RosterMemberOut { identity: member.identity, public_key: member.signature_public })
            .collect(),
    );
    Ok(response)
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

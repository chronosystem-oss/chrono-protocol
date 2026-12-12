/*
 * chrono-protocol
 * pairwise_authority.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Disposable authority/account keys; no secret response formatting.
use chrono_protocol_mls::{
    binding::CredentialBinding,
    pairwise::{IdentityStatement, PairwiseIdentitySignRequest},
    Snapshot,
};
use chrono_protocol_mls_ffi::{st_mls_evaluate_separate, st_mls_free_separate};
use openmls_basic_credential::SignatureKeyPair;
use openmls_traits::{signatures::Signer, types::SignatureScheme};
use serde_json::{json, Value};
use zeroize::{Zeroize, Zeroizing};

fn invoke(meta: Value, state: &[u8]) -> (Value, bool) {
    let mut json = serde_json::to_vec(&meta).unwrap();
    // SAFETY: live immutable buffers remain borrowed for this synchronous call;
    // output is read before the exact allocation is returned once to its owner.
    let result =
        unsafe { st_mls_evaluate_separate(json.as_ptr(), json.len(), state.as_ptr(), state.len()) };
    let value = serde_json::from_slice(unsafe {
        std::slice::from_raw_parts(result.response.ptr, result.response.len)
    })
    .unwrap();
    let returned_state = result.state.len != 0;
    unsafe { st_mls_free_separate(result) };
    json.zeroize();
    (value, returned_state)
}
#[test]
fn binary_state_typed_authority_signs_without_returning_state_and_rejects_confusion() {
    let credential = CredentialBinding {
        environment: 1,
        account: [1; 16].into(),
        device: [2; 16].into(),
        identity_epoch: 1,
    }
    .encode()
    .unwrap();
    let head = Snapshot::bootstrap(&credential).unwrap();
    let account = SignatureKeyPair::new(SignatureScheme::ED25519).unwrap();
    let mut plan = PairwiseIdentitySignRequest {
        statement: IdentityStatement {
            operation_id: [3; 16].into(),
            global_head_id: [4; 16].into(),
            credential,
            global_head_ed: head.public_identity().1.try_into().unwrap(),
            profile: "safetap.pairwise.olm.v2.fullmac.v1".into(),
            minimum_profile: "safetap.pairwise.olm.v2.fullmac.v1".into(),
            capability_revision: 1,
            protocol_version: 1,
            sub_generation: 1,
            account_ed: account.public().try_into().unwrap(),
            account_curve: [5; 32].into(),
            nonce: [6; 32].into(),
            expires_milliseconds: 1_800_000_300_000,
        },
        account_signature: vec![],
        now_milliseconds: 1_800_000_000_000,
    };
    plan.account_signature = account
        .operation_signer()
        .sign(&plan.statement.canonical_bytes().unwrap())
        .unwrap();
    let state = Zeroizing::new(head.encode_compact_secret().unwrap());
    let body = serde_json::to_vec(&plan).unwrap();
    let (out, returned_state) = invoke(
        json!({"operation":"sign_pairwise_identity","body":body}),
        &state,
    );
    assert!(out["status"] == 0 && !returned_state && out.get("state").is_none());
    assert!(out["signature"].as_array().unwrap().len() == 64);
    let (wrong_domain, _) = invoke(json!({"operation":"sign_enrollment","body":body}), &state);
    assert!(wrong_domain["status"] != 0);
    let mut value = serde_json::to_value(&plan).unwrap();
    value["extra"] = true.into();
    let (unknown, _) = invoke(
        json!({"operation":"sign_pairwise_identity","body":serde_json::to_vec(&value).unwrap()}),
        &state,
    );
    assert!(unknown["status"] != 0);
    plan.account_signature[0] ^= 1;
    let (invalid, returned_state) = invoke(
        json!({"operation":"sign_pairwise_identity","body":serde_json::to_vec(&plan).unwrap()}),
        &state,
    );
    assert!(invalid["status"] != 0 && !returned_state && invalid.get("signature").is_none());
    assert!(*state == *Zeroizing::new(head.encode_compact_secret().unwrap()));
}

#[test]
fn transition_ffi_requires_full_valid_plan_own_actor_and_never_returns_state() {
    use chrono_protocol_mls::pairwise_transition::{
        PairwiseTransitionSignRequest, TransitionConfirmation,
    };
    let value: Value = serde_json::from_str(include_str!(
        "../../../../test-vectors/transition-public-vectors.json"
    ))
    .unwrap();
    let mut confirmation: TransitionConfirmation =
        serde_json::from_value(value["confirmation"].clone()).unwrap();
    let head = Snapshot::bootstrap(&confirmation.plan.members[0].credential).unwrap();
    confirmation.plan.members[0].head_ed = head.public_identity().1.try_into().unwrap();
    let mut request = PairwiseTransitionSignRequest {
        confirmation,
        now_milliseconds: 900_000,
    };
    let state = Zeroizing::new(head.encode_compact_secret().unwrap());
    let body = serde_json::to_vec(&request).unwrap();
    assert!(body.len() < 16 * 1024);
    let (output, returned_state) = invoke(
        json!({"operation":"sign_pairwise_transition","body":body}),
        &state,
    );
    assert!(output["status"] == 0 && !returned_state && output.get("state").is_none());
    assert!(output["signature"].as_array().unwrap().len() == 64);
    let (domain, _) = invoke(
        json!({"operation":"sign_pairwise_identity","body":body}),
        &state,
    );
    assert!(domain["status"] != 0 && domain.get("signature").is_none());
    request.confirmation.actor_head_id = request.confirmation.plan.members[1].head_id;
    let (other_actor, returned_state) = invoke(
        json!({"operation":"sign_pairwise_transition","body":serde_json::to_vec(&request).unwrap()}),
        &state,
    );
    assert!(
        other_actor["status"] != 0 && !returned_state && other_actor.get("signature").is_none()
    );
    request.confirmation.actor_head_id = request.confirmation.plan.members[0].head_id;
    request.now_milliseconds = request.confirmation.plan.expires_milliseconds;
    let (expired, _) = invoke(
        json!({"operation":"sign_pairwise_transition","body":serde_json::to_vec(&request).unwrap()}),
        &state,
    );
    assert!(expired["status"] != 0 && expired.get("signature").is_none());
    let mut unknown = serde_json::to_value(request).unwrap();
    unknown["plan_digest"] = "caller-supplied".into();
    let (unknown, _) = invoke(
        json!({"operation":"sign_pairwise_transition","body":serde_json::to_vec(&unknown).unwrap()}),
        &state,
    );
    assert!(unknown["status"] != 0 && unknown.get("signature").is_none());
    assert!(*state == *Zeroizing::new(head.encode_compact_secret().unwrap()));
}

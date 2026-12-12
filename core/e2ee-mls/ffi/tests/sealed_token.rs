/*
 * chrono-protocol
 * sealed_token.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/08.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Sender hiding S4a over the real C ABI: blind token requests, issuer signatures
//! from a test key made at run time (never a real key), and finalized tokens.
use blind_rsa_signatures::{DefaultRng, KeyPairSha384PSSDeterministic, Signature};
use chrono_protocol_mls_ffi::{st_mls_evaluate, st_mls_free};
use serde_json::{json, Value};
use zeroize::Zeroizing;

fn call(request: Value) -> Value {
    let bytes = Zeroizing::new(serde_json::to_vec(&request).unwrap());
    // SAFETY: the synchronous input is live; the output is copied, then freed once.
    unsafe {
        let buffer = st_mls_evaluate(bytes.as_ptr(), bytes.len());
        let result =
            serde_json::from_slice(std::slice::from_raw_parts(buffer.ptr, buffer.len)).unwrap();
        st_mls_free(buffer);
        result
    }
}

fn body(value: Value) -> Value {
    json!(serde_json::to_vec(&value).unwrap())
}

fn bytes(value: &Value) -> Vec<u8> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b.as_u64().unwrap() as u8)
        .collect()
}

fn rejected(request: Value) -> u64 {
    let response = call(request);
    assert!(
        response["status"] != 0 && response.as_object().unwrap().len() == 1,
        "failure exposed partial result"
    );
    response["status"].as_u64().unwrap()
}

#[test]
fn tokens_round_trip_through_the_abi_and_verify() {
    let issuer = KeyPairSha384PSSDeterministic::generate(&mut DefaultRng, 2048).unwrap();
    let spki = issuer.pk.to_spki().unwrap();
    let issued = call(json!({"operation":"sealed_token_request",
        "body":body(json!({"keys":[spki],"issuer_name":"safetap-sealed","count":2}))}));
    assert_eq!(issued["status"], 0);
    let requests = bytes(&issued["wire"]);
    let pending = bytes(&issued["secret"]);
    assert_eq!(requests.len(), 2 * 259);
    assert!(issued.get("state").is_none(), "no state is read or written");
    let responses: Vec<u8> = requests
        .as_chunks::<259>()
        .0
        .iter()
        .flat_map(|r| issuer.sk.blind_sign(&r[3..]).unwrap().0)
        .collect();
    let finalized = call(json!({"operation":"sealed_token_finalize",
        "body":body(json!({"pending":pending,"responses":responses}))}));
    assert_eq!(finalized["status"], 0);
    let tokens = bytes(&finalized["wire"]);
    assert_eq!(tokens.len(), 2 * 354);
    for token in tokens.as_chunks::<354>().0.iter() {
        issuer
            .pk
            .verify(&Signature(token[98..].to_vec()), None, &token[..98])
            .unwrap();
    }
    // Wrong responses are rejected without a partial result.
    let mut tampered = responses.clone();
    tampered[10] ^= 1;
    rejected(
        json!({"operation":"sealed_token_finalize","body":body(json!({"pending":pending,"responses":tampered}))}),
    );
    // Unknown fields, three keys and an oversized batch are refused.
    rejected(json!({"operation":"sealed_token_request",
        "body":body(json!({"keys":[spki],"issuer_name":"safetap-sealed","count":1,"extra":1}))}));
    rejected(json!({"operation":"sealed_token_request",
        "body":body(json!({"keys":[spki,spki,spki],"issuer_name":"safetap-sealed","count":1}))}));
    rejected(json!({"operation":"sealed_token_request",
        "body":body(json!({"keys":[spki],"issuer_name":"safetap-sealed","count":21}))}));
    // A state is not accepted by these stateless operations.
    rejected(json!({"operation":"sealed_token_request","state":[1,2,3],
        "body":body(json!({"keys":[spki],"issuer_name":"safetap-sealed","count":1}))}));
}

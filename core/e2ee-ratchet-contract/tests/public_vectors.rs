/*
 * chrono-protocol
 * public_vectors.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use chrono_protocol_ratchet_contract::{
    CredentialBinding, Error, IdentityStatement, PrekeyBatchStatement,
};
use serde_json::Value;

fn vectors() -> Value {
    serde_json::from_str(include_str!(
        "../../../test-vectors/ratchet-public-vectors.json"
    ))
    .unwrap()
}
fn identity() -> IdentityStatement {
    serde_json::from_value(vectors()["identity"]["input"].clone()).unwrap()
}
fn batch() -> PrekeyBatchStatement {
    serde_json::from_value(vectors()["prekey_batch"]["input"].clone()).unwrap()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
#[test]
fn kotlin_public_vectors_match_exact_bytes() {
    let all = vectors();
    for (kind, bytes) in [
        ("identity", identity().canonical_bytes().unwrap()),
        ("prekey_batch", batch().canonical_bytes().unwrap()),
    ] {
        assert_eq!(bytes.len() as u64, all[kind]["length"].as_u64().unwrap());
        assert_eq!(hex(&bytes), all[kind]["canonical_hex"].as_str().unwrap());
    }
    let id = identity();
    assert_eq!(
        CredentialBinding::decode(&id.credential)
            .unwrap()
            .encode()
            .unwrap(),
        id.credential
    );
}
#[test]
fn reject_unknown_fields_profile_and_admission_replay() {
    let mut input = vectors()["identity"]["input"].clone();
    input["unknown"] = true.into();
    assert!(serde_json::from_value::<IdentityStatement>(input).is_err());
    let mut id = identity();
    let now = id.expires_milliseconds - 300_000;
    id.validate_at(now).unwrap();
    assert_eq!(id.validate_at(id.expires_milliseconds), Err(Error::Expired));
    assert!(id.validate_at(now - 1).is_err());
    id.minimum_profile = "olm.v1".into();
    assert!(id.canonical_bytes().is_err());
    id = identity();
    id.credential[8] = 0;
    assert!(id.canonical_bytes().is_err());
    id = identity();
    id.capability_revision = 2;
    assert!(id.canonical_bytes().is_err());
    id = identity();
    id.sub_generation = 0;
    assert!(id.canonical_bytes().is_err());
    id = identity();
    id.global_head_ed = [0; 32].into();
    assert!(id.canonical_bytes().is_err());
}
#[test]
fn batch_rejects_ambiguous_keys_and_time_bounds() {
    let original = batch();
    original
        .validate_at(original.not_before_milliseconds)
        .unwrap();
    assert_eq!(
        original.validate_at(original.not_after_milliseconds),
        Err(Error::Expired)
    );
    let mut b = original.clone();
    b.keys.swap(0, 1);
    assert!(b.canonical_bytes().is_err());
    b = original.clone();
    b.keys[1].key_id = b.keys[0].key_id;
    assert!(b.canonical_bytes().is_err());
    b = original.clone();
    b.keys[1].curve_key = b.keys[0].curve_key;
    assert!(b.canonical_bytes().is_err());
    b = original.clone();
    b.keys[0].curve_key = [0; 32].into();
    assert!(b.canonical_bytes().is_err());
    b = original.clone();
    b.not_after_milliseconds = u64::MAX;
    assert!(b.canonical_bytes().is_err());
    b = original;
    b.keys.clear();
    assert!(b.canonical_bytes().is_err());
}
#[test]
fn typed_fields_keep_the_json_form() {
    // Identifiers, keys and profiles are newtypes; their JSON stays the plain value.
    let all = vectors();
    assert_eq!(
        serde_json::to_value(identity()).unwrap(),
        all["identity"]["input"]
    );
    assert_eq!(
        serde_json::to_value(batch()).unwrap(),
        all["prekey_batch"]["input"]
    );
}

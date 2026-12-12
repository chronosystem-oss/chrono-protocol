/*
 * chrono-protocol
 * transition_vectors.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use chrono_protocol_ratchet_contract::{CredentialBinding, transition::*};
use serde_json::Value;

fn vector() -> Value {
    serde_json::from_str(include_str!(
        "../../../test-vectors/transition-public-vectors.json"
    ))
    .unwrap()
}
fn samples() -> (SessionRoster, TransitionPlan, TransitionConfirmation) {
    let v = vector();
    (
        serde_json::from_value(v["old_roster"].clone()).unwrap(),
        serde_json::from_value(v["plan"].clone()).unwrap(),
        serde_json::from_value(v["confirmation"].clone()).unwrap(),
    )
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn exact_python_struct_sha256_public_vectors() {
    let v = vector();
    let (old, plan, confirmation) = samples();
    assert_eq!(
        hex(&old.canonical_bytes().unwrap()),
        v["roster_hex"].as_str().unwrap()
    );
    assert_eq!(
        hex(&old.digest().unwrap().0),
        v["roster_sha256"].as_str().unwrap()
    );
    assert_eq!(
        hex(&plan.canonical_bytes(&old).unwrap()),
        v["plan_hex"].as_str().unwrap()
    );
    assert_eq!(
        hex(&plan.digest(&old).unwrap().0),
        v["plan_sha256"].as_str().unwrap()
    );
    assert_eq!(
        hex(&confirmation.canonical_bytes().unwrap()),
        v["confirmation_hex"].as_str().unwrap()
    );
    // Reserved generations are not required to be consecutive.
    assert_eq!(plan.new_generation, 12);
    assert_eq!(old.generation, 7);
    plan.validate_at(&old, 900_000).unwrap();
}

#[test]
fn rejects_roster_reordering_identity_alias_and_creator_mixup() {
    let (old, _, _) = samples();
    let mut bad = old.clone();
    bad.members.swap(0, 1);
    assert!(bad.validate().is_err());
    let mut bad = old.clone();
    bad.members[1] = bad.members[0].clone();
    assert!(bad.validate().is_err());
    let mut bad = old.clone();
    bad.members[0].user_id = [99; 16].into();
    assert!(bad.validate().is_err());
    let mut bad = old.clone();
    bad.creator_head_id = bad.members[0].head_id;
    assert!(bad.validate().is_err());
    let mut bad = old.clone();
    bad.members[1].credential[25..41].copy_from_slice(&old.members[0].credential[25..41]);
    assert!(bad.validate().is_err());
}

#[test]
fn rejects_cross_environment_old_and_new_even_with_same_users() {
    let (old, mut plan, _) = samples();
    for member in &mut plan.members {
        let mut credential = CredentialBinding::decode(&member.credential).unwrap();
        credential.environment = 2;
        member.credential = credential.encode().unwrap();
    }
    assert!(plan.validate(&old).is_err());
    let (_, mut plan, _) = samples();
    plan.members[1].credential[8] = 2;
    assert!(plan.validate(&old).is_err());
}

#[test]
fn rejects_changed_old_binding_profile_user_or_generation() {
    let (old, plan, _) = samples();
    for field in [
        "thread_id",
        "old_scope_id",
        "old_roster_digest",
        "old_protocol",
        "old_profile",
        "new_generation",
        "old_generation",
        "minimum_profile",
        "profile",
        "reason",
    ] {
        let mut value = serde_json::to_value(&plan).unwrap();
        match field {
            "new_generation" => value[field] = Value::from(old.generation),
            "old_generation" => value[field] = Value::from(8),
            "reason" => value[field] = Value::from(4),
            "old_protocol" | "old_profile" | "minimum_profile" | "profile" => {
                value[field] = Value::from("unknown")
            }
            _ => value[field][0] = Value::from(1),
        }
        let bad: TransitionPlan = serde_json::from_value(value).unwrap();
        assert!(bad.validate(&old).is_err(), "{field}");
    }
    let mut bad = plan.clone();
    bad.new_generation = u64::MAX;
    assert!(bad.validate(&old).is_err());
    let mut bad = plan.clone();
    bad.new_intent_id = old.scope_id;
    assert!(bad.validate(&old).is_err());
    let mut changed = old.clone();
    changed.creator_head_id = old.members[0].head_id;
    changed.creator_subidentity_id = old.members[0].subidentity_id;
    assert!(plan.validate(&changed).is_err());
    let mut bad = plan.clone();
    bad.members[1].user_id = [19; 16].into();
    let mut credential = CredentialBinding::decode(&bad.members[1].credential).unwrap();
    credential.account = [19; 16].into();
    bad.members[1].credential = credential.encode().unwrap();
    assert!(bad.validate(&old).is_err());
}

#[test]
fn admission_ttl_is_separate_from_accepted_receipt_lookup() {
    let (old, plan, _) = samples();
    assert!(plan.validate_at(&old, plan.expires_milliseconds).is_err());
    assert!(
        plan.validate_at(&old, plan.expires_milliseconds - 300_001)
            .is_err()
    );
    assert!(plan.validate_at(&old, 0).is_err());
    plan.validate_at(&old, plan.expires_milliseconds - 300_000)
        .unwrap();
    // Canonical accepted-proof framing intentionally has no clock parameter.
    plan.canonical_bytes(&old).unwrap();
}

#[test]
fn confirmation_recomputes_digest_and_rejects_unknown_metadata() {
    let (_, _, confirmation) = samples();
    let original = confirmation.canonical_bytes().unwrap();
    let mut changed = confirmation.clone();
    changed.plan.reason = 1;
    assert_ne!(original, changed.canonical_bytes().unwrap());
    let mut bad = confirmation.clone();
    bad.actor_head_id = [99; 16].into();
    assert!(bad.canonical_bytes().is_err());
    let mut bad = confirmation.clone();
    bad.operation_id = [0; 16].into();
    assert!(bad.canonical_bytes().is_err());
    let mut value = serde_json::to_value(confirmation).unwrap();
    value["plan_digest"] = Value::from("caller-substitution");
    assert!(serde_json::from_value::<TransitionConfirmation>(value).is_err());
}

#[test]
fn typed_fields_keep_the_json_form() {
    // Identifiers, keys, digests and profiles are newtypes; their JSON stays the plain value.
    let v = vector();
    let (old, plan, confirmation) = samples();
    assert_eq!(serde_json::to_value(old).unwrap(), v["old_roster"]);
    assert_eq!(serde_json::to_value(plan).unwrap(), v["plan"]);
    assert_eq!(
        serde_json::to_value(confirmation).unwrap(),
        v["confirmation"]
    );
}

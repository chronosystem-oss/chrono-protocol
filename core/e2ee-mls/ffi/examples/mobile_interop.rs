/*
 * chrono-protocol
 * mobile_interop.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/28.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Disposable two-platform protocol probe, NOT a production key-storage example.
//! All identities and content are dummy; newly generated secret state stays in
//! each owner's private test directory. Never use this plaintext fixture store
//! for real keys. No state, ciphertext or plaintext is printed.
use chrono_protocol_mls::binding::CredentialBinding;
use chrono_protocol_mls_ffi::{st_mls_evaluate, st_mls_free};
use serde_json::{json, Value};
use std::{fs::OpenOptions, io::Write, os::unix::fs::OpenOptionsExt, path::Path};
use zeroize::Zeroize;

fn call(request: Value) -> Value {
    let mut bytes = serde_json::to_vec(&request).unwrap();
    // SAFETY: input lives synchronously; copy output then free exactly once.
    let buffer = unsafe { st_mls_evaluate(bytes.as_ptr(), bytes.len()) };
    assert!(!buffer.ptr.is_null());
    let value =
        serde_json::from_slice(unsafe { std::slice::from_raw_parts(buffer.ptr, buffer.len) });
    unsafe { st_mls_free(buffer) };
    bytes.zeroize();
    value.expect("fixture response must be JSON")
}
fn ok(request: Value) -> Value {
    let value = call(request);
    assert!(value["status"] == 0, "fixture operation rejected");
    value
}
fn identity(value: u8) -> Vec<u8> {
    CredentialBinding {
        environment: 1,
        account: [value; 16],
        device: [value + 10; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}
fn save(dir: &Path, name: &str, value: Value) {
    let mut bytes = serde_json::to_vec(&value).unwrap();
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(dir.join(name))
        .expect("fresh dummy output required");
    file.write_all(&bytes).unwrap();
    file.sync_all().unwrap();
    bytes.zeroize();
}
fn load(dir: &Path, name: &str) -> Value {
    let mut bytes = std::fs::read(dir.join(name)).unwrap();
    assert!(bytes.len() < 32 * 1024 * 1024);
    let value = serde_json::from_slice(&bytes).unwrap();
    bytes.zeroize();
    value
}
fn route(sender: u8, recipient: u8, logical: u8) -> Value {
    json!({"version":1,"environment":1,"thread_id":vec![3;16],"group_id":vec![4;16],
        "group_generation":1,"mls_epoch":1,"sender_credential":identity(sender),
        "recipient_credential":identity(recipient),"logical_id":vec![logical;16],
        "attempt_id":vec![logical+1;16]})
}
pub fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert!(
        args.len() == 3,
        "usage: mobile_interop offer|send|reply|finish DUMMY_DIR"
    );
    let dir = Path::new(&args[2]);
    assert!(dir.is_absolute() && dir.is_dir());
    match args[1].as_str() {
        "offer" => {
            let b = ok(json!({"operation":"bootstrap_bound","identity":identity(2)}));
            let public = ok(json!({"operation":"public_identity","state":b["state"]}));
            let package = ok(json!({"operation":"key_package","state":b["state"]}));
            save(dir, "recipient-private.json", package["state"].clone());
            save(
                dir,
                "offer.json",
                json!({"public_key":public["public_key"],"wire":package["wire"]}),
            );
        }
        "send" => {
            let offer = load(dir, "offer.json");
            let a = ok(json!({"operation":"bootstrap_bound","identity":identity(1)}));
            let public = ok(json!({"operation":"public_identity","state":a["state"]}));
            let open = ok(json!({"operation":"open_pinned","state":a["state"],
                "group_id":vec![4;16],"peer_identity":identity(2),
                "key_package":offer["wire"],"public_key":offer["public_key"]}));
            let a = ok(json!({"operation":"merge","state":open["state"]}));
            let sent = ok(json!({"operation":"send_bound","state":a["state"],
                "binding":route(1,2,5),"body":b"public dummy cross-platform request".to_vec()}));
            save(dir, "sender-private.json", sent["state"].clone());
            save(
                dir,
                "dispatch.json",
                json!({"welcome":open["welcome"],
                "public_key":public["public_key"],"wire":sent["wire"]}),
            );
        }
        "reply" => {
            let dispatch = load(dir, "dispatch.json");
            let b = ok(
                json!({"operation":"join_pinned","state":load(dir,"recipient-private.json"),
                "group_id":vec![4;16],"peer_identity":identity(1),
                "welcome":dispatch["welcome"],"public_key":dispatch["public_key"]}),
            );
            let mut altered = route(1, 2, 5);
            altered["thread_id"] = json!(vec![99; 16]);
            assert!(
                call(json!({"operation":"receive_bound","state":b["state"],
                "binding":altered,"wire":dispatch["wire"]}))["status"]
                    != 0
            );
            let received = ok(json!({"operation":"receive_bound","state":b["state"],
                "binding":route(1,2,5),"wire":dispatch["wire"]}));
            assert!(
                received["plaintext"] == json!(b"public dummy cross-platform request".to_vec())
            );
            assert!(
                call(
                    json!({"operation":"receive_bound","state":received["state"],
                "binding":route(1,2,5),"wire":dispatch["wire"]})
                )["status"]
                    != 0
            );
            let reply = ok(json!({"operation":"send_bound","state":received["state"],
                "binding":route(2,1,7),"body":b"public dummy cross-platform response".to_vec()}));
            save(dir, "reply.json", json!({"wire":reply["wire"]}));
        }
        "finish" => {
            let reply = load(dir, "reply.json");
            let a = ok(
                json!({"operation":"receive_bound","state":load(dir,"sender-private.json"),
                "binding":route(2,1,7),"wire":reply["wire"]}),
            );
            assert!(a["plaintext"] == json!(b"public dummy cross-platform response".to_vec()));
        }
        _ => panic!("unknown fixture phase"),
    }
    println!("chrono-protocol MLS interop {}: passed", args[1]);
}

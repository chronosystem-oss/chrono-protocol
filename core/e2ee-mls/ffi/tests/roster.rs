/*
 * chrono-protocol
 * roster.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/05.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Multi-member roster groups over the real C ABI. Dynamic dummy state only;
//! secret responses are never printed.
use chrono_protocol_mls::binding::CredentialBinding;
use chrono_protocol_mls_ffi::{st_mls_evaluate, st_mls_free};
use serde_json::{json, Value};
use zeroize::Zeroizing;

fn call(request: Value) -> Value {
    let bytes = Zeroizing::new(serde_json::to_vec(&request).unwrap());
    // SAFETY: the synchronous input is live and the returned buffer is freed
    // once after copying; only this dummy test owns these pointers.
    unsafe {
        let buffer = st_mls_evaluate(bytes.as_ptr(), bytes.len());
        let result =
            serde_json::from_slice(std::slice::from_raw_parts(buffer.ptr, buffer.len)).unwrap();
        st_mls_free(buffer);
        result
    }
}
fn ok(request: Value) -> Value {
    let response = call(request);
    assert!(response["status"] == 0, "dummy ABI operation rejected");
    response
}
fn reject(request: Value) {
    let response = call(request);
    assert!(
        response["status"] != 0 && response.as_object().unwrap().len() == 1,
        "failure exposed partial result"
    );
}

struct Member {
    state: Value,
    identity: Value,
    public_key: Value,
}

impl Member {
    fn new(account: u8) -> Self {
        let identity = CredentialBinding {
            environment: 1,
            account: [account; 16],
            device: [account + 50; 16],
            identity_epoch: 1,
        }
        .encode()
        .unwrap();
        let state = ok(json!({"operation":"bootstrap_bound","identity":identity}))["state"].clone();
        let public = ok(json!({"operation":"public_identity","state":state}));
        Self {
            state,
            identity: public["identity"].clone(),
            public_key: public["public_key"].clone(),
        }
    }
    fn pin(&self) -> Value {
        json!({"identity":self.identity,"public_key":self.public_key})
    }
    fn invite(&mut self) -> Value {
        let response = ok(json!({"operation":"key_package","state":self.state}));
        self.state = response["state"].clone();
        json!({"identity":self.identity,"public_key":self.public_key,"key_package":response["wire"]})
    }
}

const GROUP: [u8; 16] = [61; 16];

#[test]
fn roster_groups_cross_the_abi_and_reject_bad_fields() {
    let mut a = Member::new(1);
    let mut b = Member::new(2);
    let mut c = Member::new(3);
    let opened = ok(
        json!({"operation":"roster_open","state":a.state,"group_id":GROUP,"roster":[b.invite(), c.invite()]}),
    );
    assert!(opened["removed"] == false && opened["members"].as_array().unwrap().len() == 2);
    let welcome = opened["welcome"].clone();
    a.state = ok(json!({"operation":"roster_merge","state":opened["state"],"group_id":GROUP}))
        ["state"]
        .clone();
    let joined = ok(
        json!({"operation":"roster_join","state":b.state,"group_id":GROUP,"welcome":welcome,"roster":[a.pin(), c.pin()]}),
    );
    assert!(joined["epoch"] == 1);
    b.state = joined["state"].clone();
    c.state = ok(json!({"operation":"roster_join","state":c.state,"group_id":GROUP,"welcome":welcome,"roster":[a.pin(), b.pin()]}))["state"].clone();

    let sent = ok(
        json!({"operation":"roster_send","state":c.state,"group_id":GROUP,"body":b"from c".to_vec()}),
    );
    c.state = sent["state"].clone();
    for member in [&mut a, &mut b] {
        let got = ok(
            json!({"operation":"roster_receive","state":member.state,"group_id":GROUP,"wire":sent["wire"]}),
        );
        assert!(got["plaintext"] == json!(b"from c".to_vec()) && got["identity"] == c.identity);
        member.state = got["state"].clone();
    }
    // The exporter also works for roster groups and agrees across members.
    let export = json!({"label":"Chrono test exporter v1","context":[7],"length":32});
    let ea = ok(
        json!({"operation":"group_export_secret","state":a.state,"group_id":GROUP,"export":export}),
    );
    let eb = ok(
        json!({"operation":"group_export_secret","state":b.state,"group_id":GROUP,"export":export}),
    );
    assert!(ea["secret"] == eb["secret"]);

    // Remove C; B accepts only the expected roster; C learns it was removed.
    let removed = ok(
        json!({"operation":"roster_remove","state":a.state,"group_id":GROUP,"roster":[c.pin()]}),
    );
    let commit = removed["wire"].clone();
    a.state = ok(json!({"operation":"roster_merge","state":removed["state"],"group_id":GROUP}))
        ["state"]
        .clone();
    reject(
        json!({"operation":"roster_receive_control","state":b.state,"group_id":GROUP,"wire":commit,"roster":[a.pin(), c.pin()]}),
    );
    b.state = ok(json!({"operation":"roster_receive_control","state":b.state,"group_id":GROUP,"wire":commit,"roster":[a.pin()]}))["state"].clone();
    let gone = ok(
        json!({"operation":"roster_receive_control","state":c.state,"group_id":GROUP,"wire":commit,"roster":[]}),
    );
    assert!(gone["removed"] == true);
    reject(json!({"operation":"roster_send","state":gone["state"],"group_id":GROUP,"body":[1]}));
    let retired = ok(json!({"operation":"roster_retire","state":gone["state"],"group_id":GROUP}));
    reject(json!({"operation":"roster_retire","state":retired["state"],"group_id":GROUP}));

    // Field validation: missing/extra roster, KeyPackage where none is allowed, bad sizes.
    let mut d = Member::new(4);
    let invite = d.invite();
    reject(json!({"operation":"roster_add","state":a.state,"group_id":GROUP}));
    reject(json!({"operation":"roster_update","state":a.state,"group_id":GROUP,"roster":[]}));
    reject(json!({"operation":"roster_add","state":a.state,"group_id":GROUP,"roster":[d.pin()]}));
    reject(json!({"operation":"roster_remove","state":a.state,"group_id":GROUP,"roster":[invite]}));
    reject(
        json!({"operation":"roster_add","state":a.state,"group_id":GROUP,
        "roster":[{"identity":d.identity,"public_key":[1,2,3],"key_package":invite["key_package"]}]}),
    );
    reject(
        json!({"operation":"roster_add","state":a.state,"group_id":GROUP,
        "roster":[{"identity":d.identity,"public_key":d.public_key,"key_package":invite["key_package"],"extra":1}]}),
    );
    reject(json!({"operation":"roster_send","state":a.state,"group_id":[1,2,3],"body":[1]}));
    reject(
        json!({"operation":"roster_send","state":a.state,"group_id":GROUP,"body":[1],"wire":[1]}),
    );
    let added =
        ok(json!({"operation":"roster_add","state":a.state,"group_id":GROUP,"roster":[invite]}));
    assert!(added["members"].as_array().unwrap().len() == 2 && added.get("welcome").is_some());
    let cleared = ok(json!({"operation":"roster_clear","state":added["state"],"group_id":GROUP}));
    assert!(cleared["members"].as_array().unwrap().len() == 1);
}

/// 999 invitations cross the ABI in one call; the Commit and Welcome above 1 MiB come back
/// and are accepted, and the bounds around them hold.
#[test]
fn a_thousand_members_cross_the_abi() {
    const GROUP: [u8; 16] = [62; 16];
    let numbered = |number: u16| {
        let mut account = [0x5a; 16];
        account[..2].copy_from_slice(&number.to_be_bytes());
        let mut device = [0xa5; 16];
        device[..2].copy_from_slice(&number.to_be_bytes());
        let identity = CredentialBinding {
            environment: 1,
            account,
            device,
            identity_epoch: 1,
        }
        .encode()
        .unwrap();
        let state = ok(json!({"operation":"bootstrap_bound","identity":identity}))["state"].clone();
        let public = ok(json!({"operation":"public_identity","state":state}));
        Member {
            state,
            identity: public["identity"].clone(),
            public_key: public["public_key"].clone(),
        }
    };
    let creator = numbered(1);
    let numbers: Vec<u16> = (2..=1001).collect();
    let mut invited: Vec<(Member, Value)> = std::thread::scope(|scope| {
        let workers: Vec<_> = numbers
            .chunks(200)
            .map(|part| {
                scope.spawn(move || {
                    part.iter()
                        .map(|number| {
                            let mut member = numbered(*number);
                            let invite = member.invite();
                            (member, invite)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect()
    });
    let all: Vec<&Value> = invited.iter().map(|(_, invite)| invite).collect();
    reject(json!({"operation":"roster_open","state":creator.state,"group_id":GROUP,"roster":all}));
    let opened = ok(
        json!({"operation":"roster_open","state":creator.state,"group_id":GROUP,"roster":all[..999]}),
    );
    let mebibyte = 1024 * 1024;
    let size = |field: &str| opened[field].as_array().unwrap().len();
    assert!(size("wire") > mebibyte && size("welcome") > mebibyte);
    assert!(opened["members"].as_array().unwrap().len() == 999);
    let creator_state =
        ok(json!({"operation":"roster_merge","state":opened["state"],"group_id":GROUP}))["state"]
            .clone();

    invited.truncate(999);
    let (last, _) = invited.pop().unwrap();
    let mut expected: Vec<Value> = invited.iter().map(|(member, _)| member.pin()).collect();
    expected.push(creator.pin());
    let join = |welcome: &Value| json!({"operation":"roster_join","state":last.state,"group_id":GROUP,"welcome":welcome,"roster":expected});
    let too_long = json!(vec![0u8; 4 * mebibyte + 1]);
    reject(join(&too_long));
    let joined = ok(join(&opened["welcome"]));

    // The creator's key update is a Commit above 1 MiB.
    let updated = ok(json!({"operation":"roster_update","state":creator_state,"group_id":GROUP}));
    assert!(updated["wire"].as_array().unwrap().len() > mebibyte);
    let control = |wire: &Value| json!({"operation":"roster_receive_control","state":joined["state"],"group_id":GROUP,"wire":wire,"roster":expected});
    reject(control(&too_long));
    let followed = ok(control(&updated["wire"]));
    assert!(followed["epoch"] == 2);
    let creator_state =
        ok(json!({"operation":"roster_merge","state":updated["state"],"group_id":GROUP}))["state"]
            .clone();

    let sent = ok(
        json!({"operation":"roster_send","state":creator_state,"group_id":GROUP,"body":b"hello".to_vec()}),
    );
    let receive = |wire: &Value| json!({"operation":"roster_receive","state":followed["state"],"group_id":GROUP,"wire":wire});
    assert!(ok(receive(&sent["wire"]))["plaintext"] == json!(b"hello".to_vec()));
    // Application messages keep the 1 MiB bound, whatever the content.
    reject(receive(&json!(vec![0u8; mebibyte + 1])));
}

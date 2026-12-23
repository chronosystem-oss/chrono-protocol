/*
 * chrono-protocol
 * interop.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/23.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! The SDK's groups are plain MLS groups: other implementations join them, and the SDK
//! joins theirs. Output has names, epochs, sizes and outcomes; no keys or plaintext.
use chrono_protocol_mls_conformance::{
    chrono::Chrono, identity, mls_rs_peer::MlsRs, upstream::Upstream, Peer, Pin,
};

type Members = Vec<Box<dyn Peer>>;

fn others(members: &[Box<dyn Peer>], index: usize) -> Vec<Pin> {
    members
        .iter()
        .enumerate()
        .filter(|(other, _)| *other != index)
        .map(|(_, member)| member.pin())
        .collect()
}

/// Everybody sends one message that everybody else reads; all agree on epoch and exporter.
fn check_group(members: &mut Members, step: &str) {
    for sender in 0..members.len() {
        let body = format!("{step} from {sender}");
        let wire = members[sender].send(body.as_bytes());
        let from = members[sender].pin().0;
        for reader in (0..members.len()).filter(|reader| *reader != sender) {
            let mut tampered = wire.clone();
            let last = tampered.len() - 1;
            tampered[last] ^= 1;
            assert!(
                members[reader].receive(&tampered).is_err(),
                "tampered message accepted by {}",
                members[reader].name()
            );
            let (plaintext, identity) = members[reader].receive(&wire).unwrap_or_else(|error| {
                panic!(
                    "{step}: {} to {}: {error}",
                    members[sender].name(),
                    members[reader].name()
                )
            });
            assert!(plaintext == body.as_bytes() && identity == from);
        }
    }
    let epoch = members[0].epoch();
    for length in [16, 32, 64] {
        let secret = members[0].export("Chrono test exporter v1", b"interop", length);
        assert_eq!(secret.len(), length);
        for member in members.iter_mut() {
            assert_eq!(member.epoch(), epoch, "{step}: {}", member.name());
            // Not assert_eq!: a failure must not print the secret.
            assert!(
                member.export("Chrono test exporter v1", b"interop", length) == secret,
                "{step}: exporter of {}",
                member.name()
            );
        }
    }
    let names: Vec<_> = members.iter().map(|member| member.name()).collect();
    println!(
        "interop step={step} epoch={epoch} members={} messages={} tampered-refused={} exporter-equal=true",
        names.join(","),
        members.len(),
        members.len() * (members.len() - 1)
    );
}

fn commit_to_others(members: &mut Members, committer: usize, commit: &[u8]) {
    for index in (0..members.len()).filter(|index| *index != committer) {
        let expected = others(members, index);
        let name = members[index].name();
        members[index]
            .receive_commit(commit, &expected)
            .unwrap_or_else(|error| panic!("Commit refused by {name}: {error}"));
    }
}

/// `creator` opens the group with everybody else in `members`, then every member commits
/// a key update, and `late` is added by the last member and removed by the first.
fn scenario(mut members: Members, mut late: Box<dyn Peer>) {
    let invited: Vec<_> = members[1..]
        .iter_mut()
        .map(|member| (member.pin(), member.key_package()))
        .collect();
    let (_, welcome) = members[0].open(&invited);
    for index in 1..members.len() {
        let expected = others(&members, index);
        let name = members[index].name();
        members[index]
            .join(&welcome, &expected)
            .unwrap_or_else(|error| panic!("Welcome refused by {name}: {error}"));
    }
    println!(
        "interop created-by={} welcome-bytes={}",
        members[0].name(),
        welcome.len()
    );
    check_group(&mut members, "created");

    for committer in 0..members.len() {
        let before = members[0].export("Chrono test exporter v1", b"interop", 32);
        let commit = members[committer].update();
        commit_to_others(&mut members, committer, &commit);
        let after = members[0].export("Chrono test exporter v1", b"interop", 32);
        assert!(before != after, "a key update changes the keys");
        println!("interop update-by={}", members[committer].name());
        check_group(&mut members, "updated");
    }

    let adder = members.len() - 1;
    let (pin, key_package) = (late.pin(), late.key_package());
    let (commit, welcome) = members[adder].add(&pin, &key_package);
    members.push(late);
    for index in 0..adder {
        let expected = others(&members, index);
        members[index].receive_commit(&commit, &expected).unwrap();
    }
    let joined = members.len() - 1;
    let expected = others(&members, joined);
    members[joined].join(&welcome, &expected).unwrap();
    println!(
        "interop added={} by={}",
        members[joined].name(),
        members[adder].name()
    );
    check_group(&mut members, "added");

    let mut removed = members.pop().unwrap();
    let commit = members[0].remove(&removed.pin());
    commit_to_others(&mut members, 0, &commit);
    let wire = members[0].send(b"after the removal");
    assert!(removed.receive(&wire).is_err());
    for member in &mut members[1..] {
        assert!(member.receive(&wire).unwrap().0 == b"after the removal");
    }
    println!(
        "interop removed={} by={} removed-can-read=false",
        removed.name(),
        members[0].name()
    );
    check_group(&mut members, "removed");
}

fn chrono(account: u8) -> Box<dyn Peer> {
    Box::new(Chrono::new(&identity(account)))
}
fn upstream(account: u8) -> Box<dyn Peer> {
    Box::new(Upstream::new(&identity(account)))
}
fn mls_rs(account: u8) -> Box<dyn Peer> {
    Box::new(MlsRs::new(&identity(account)))
}

#[test]
fn chrono_creates_and_the_others_join() {
    scenario(vec![chrono(1), upstream(2), mls_rs(3)], mls_rs(4));
}

#[test]
fn upstream_openmls_creates_and_the_others_join() {
    scenario(vec![upstream(1), mls_rs(2), chrono(3)], upstream(4));
}

#[test]
fn mls_rs_creates_and_the_others_join() {
    scenario(vec![mls_rs(1), chrono(2), upstream(3)], chrono(4));
}

#[test]
fn a_welcome_or_commit_changed_in_one_byte_is_refused() {
    let makers: [fn(u8) -> Box<dyn Peer>; 3] = [chrono, upstream, mls_rs];
    for (position, make) in makers.iter().enumerate() {
        let mut creator = chrono(1);
        let mut joiner = make(2);
        let key_package = joiner.key_package();
        let (_, mut welcome) = creator.open(&[(joiner.pin(), key_package)]);
        let last = welcome.len() - 1;
        welcome[last] ^= 1;
        assert!(joiner.join(&welcome, &[creator.pin()]).is_err());

        let mut joiner = make(3 + position as u8);
        let mut creator = chrono(1);
        let key_package = joiner.key_package();
        let (_, welcome) = creator.open(&[(joiner.pin(), key_package)]);
        joiner.join(&welcome, &[creator.pin()]).unwrap();
        let mut commit = creator.update();
        let last = commit.len() - 1;
        commit[last] ^= 1;
        assert!(joiner.receive_commit(&commit, &[creator.pin()]).is_err());
        commit[last] ^= 1;
        joiner.receive_commit(&commit, &[creator.pin()]).unwrap();
        println!(
            "interop tampered-welcome-and-commit-refused-by={}",
            joiner.name()
        );
    }
}

/*
 * chrono-protocol
 * roster_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/05.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Multi-member roster groups. Fresh dummy states only; secrets are never printed.
use super::roster::*;
use super::*;

fn identity(account: u8) -> Vec<u8> {
    CredentialBinding {
        environment: 1,
        account: [account; 16],
        device: [account.wrapping_add(100); 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}

struct Member {
    state: Snapshot,
}

impl Member {
    fn new(account: u8) -> Self {
        Self {
            state: Snapshot::bootstrap(&identity(account)).unwrap(),
        }
    }
    fn pin(&self) -> RosterMember {
        let (identity, public) = self.state.public_identity();
        RosterMember {
            identity: identity.to_vec(),
            signature_public: public.to_vec(),
        }
    }
    /// Publishes a KeyPackage; the private init key stays in this member's state.
    fn invite(&mut self) -> RosterInvite {
        let prepared = evaluate(&self.state, Operation::KeyPackage).unwrap();
        self.state = prepared.next;
        RosterInvite {
            member: self.pin(),
            key_package: prepared.wire.unwrap(),
        }
    }
}

const GROUP: [u8; 16] = [42; 16];

fn others(all: &[&Member], me: &Member) -> Vec<RosterMember> {
    all.iter()
        .filter(|m| m.pin() != me.pin())
        .map(|m| m.pin())
        .collect()
}

/// A, B and C in one group; A created it.
fn three() -> (Member, Member, Member) {
    let mut a = Member::new(1);
    let mut b = Member::new(2);
    let mut c = Member::new(3);
    let opened = roster_open(&a.state, &GROUP, &[b.invite(), c.invite()]).unwrap();
    let welcome = opened.prepared.welcome.clone().unwrap();
    a.state = roster_merge(&opened.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    b.state = roster_join(&b.state, &GROUP, &welcome, &[a.pin(), c.pin()])
        .unwrap()
        .prepared
        .next;
    c.state = roster_join(&c.state, &GROUP, &welcome, &[a.pin(), b.pin()])
        .unwrap()
        .prepared
        .next;
    (a, b, c)
}

fn send(from: &mut Member, body: &[u8]) -> Vec<u8> {
    let sent = roster_send(&from.state, &GROUP, body).unwrap();
    from.state = sent.prepared.next;
    sent.prepared.wire.unwrap()
}

fn receive(to: &mut Member, wire: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let got = roster_receive(&to.state, &GROUP, wire).unwrap();
    to.state = got.prepared.next;
    (got.sender.unwrap(), got.prepared.plaintext.unwrap())
}

#[test]
fn three_members_exchange_messages_and_agree_on_exported_secrets() {
    let (mut a, mut b, mut c) = three();
    for (sender, body) in [(0, b"from-a".as_slice()), (1, b"from-b"), (2, b"from-c")] {
        let mut all = [&mut a, &mut b, &mut c];
        let expected_sender = all[sender].pin().identity;
        let wire = send(all[sender], body);
        for (index, member) in all.iter_mut().enumerate() {
            if index == sender {
                continue;
            }
            let (from, plaintext) = receive(member, &wire);
            assert!(from == expected_sender && plaintext == body);
        }
    }
    let secrets: Vec<_> = [&a, &b, &c]
        .iter()
        .map(|m| {
            export_secret_in_group(&m.state, &GROUP, "Chrono test exporter v1", b"g", 32).unwrap()
        })
        .collect();
    assert!(secrets[0] == secrets[1] && secrets[1] == secrets[2] && secrets[0].1 == 1);
}

#[test]
fn adding_and_removing_members_moves_the_roster_and_locks_out_the_removed_member() {
    let (mut a, mut b, mut c) = three();
    let mut d = Member::new(4);
    // A adds D; B and C accept the Commit only with the expected roster.
    let added = roster_add(&a.state, &GROUP, &[d.invite()]).unwrap();
    let (commit, welcome) = (
        added.prepared.wire.clone().unwrap(),
        added.prepared.welcome.clone().unwrap(),
    );
    a.state = roster_merge(&added.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    let everyone = [&a, &b, &c, &d];
    let b_expected = others(&everyone, &b);
    let c_expected = others(&everyone, &c);
    let d_expected = others(&everyone, &d);
    b.state = roster_receive_control(&b.state, &GROUP, &commit, &b_expected)
        .unwrap()
        .prepared
        .next;
    c.state = roster_receive_control(&c.state, &GROUP, &commit, &c_expected)
        .unwrap()
        .prepared
        .next;
    d.state = roster_join(&d.state, &GROUP, &welcome, &d_expected)
        .unwrap()
        .prepared
        .next;
    let wire = send(&mut d, b"hello from d");
    assert!(receive(&mut a, &wire).1 == b"hello from d");

    // B removes C. C learns it was removed and can no longer read or send.
    let removed = roster_remove(&b.state, &GROUP, &[c.pin()]).unwrap();
    let commit = removed.prepared.wire.clone().unwrap();
    b.state = roster_merge(&removed.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    let (a_after, d_after) = {
        let after = [&a, &b, &d];
        (others(&after, &a), others(&after, &d))
    };
    a.state = roster_receive_control(&a.state, &GROUP, &commit, &a_after)
        .unwrap()
        .prepared
        .next;
    d.state = roster_receive_control(&d.state, &GROUP, &commit, &d_after)
        .unwrap()
        .prepared
        .next;
    let gone = roster_receive_control(&c.state, &GROUP, &commit, &[]).unwrap();
    assert!(gone.removed);
    c.state = gone.prepared.next;
    let wire = send(&mut a, b"after removal");
    assert!(receive(&mut b, &wire).1 == b"after removal");
    assert!(matches!(
        roster_receive(&c.state, &GROUP, &wire),
        Err(Error::StateUnavailable)
    ));
    assert!(matches!(
        roster_send(&c.state, &GROUP, b"x"),
        Err(Error::StateUnavailable)
    ));
    // A removed member's state survives an encode/decode round trip.
    let decoded = Snapshot::decode_secret(&c.state.encode_secret().unwrap()).unwrap();
    assert!(matches!(
        roster_send(&decoded, &GROUP, b"x"),
        Err(Error::StateUnavailable)
    ));
    // The removed member retires the group: state and pin are gone, the id is free.
    let before = c.state.encode_secret().unwrap().len();
    let retired = roster_retire(&decoded, &GROUP).unwrap().prepared.next;
    assert!(retired.rosters.is_empty() && retired.encode_secret().unwrap().len() < before);
    assert!(matches!(
        roster_send(&retired, &GROUP, b"x"),
        Err(Error::StateUnavailable)
    ));
    assert!(MlsGroup::load(
        retired.provider().unwrap().storage(),
        &GroupId::from_slice(&GROUP)
    )
    .unwrap()
    .is_none());
    // An active member with an own pending Commit cannot retire until it is resolved.
    let pending = roster_update(&a.state, &GROUP).unwrap().prepared.next;
    assert!(matches!(
        roster_retire(&pending, &GROUP),
        Err(Error::UnsupportedControl)
    ));
}

#[test]
fn unexpected_rosters_are_rejected_without_changing_state() {
    let mut a = Member::new(1);
    let mut b = Member::new(2);
    let mut c = Member::new(3);
    let stranger = Member::new(9);
    let opened = roster_open(&a.state, &GROUP, &[b.invite(), c.invite()]).unwrap();
    let welcome = opened.prepared.welcome.clone().unwrap();
    a.state = roster_merge(&opened.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    // Missing C, an extra stranger, or C with another signature key: all rejected.
    let mut wrong_key = c.pin();
    wrong_key.signature_public = stranger.pin().signature_public;
    for expected in [
        vec![a.pin()],
        vec![a.pin(), c.pin(), stranger.pin()],
        vec![a.pin(), wrong_key],
    ] {
        let before = b.state.encode_secret().unwrap();
        assert!(roster_join(&b.state, &GROUP, &welcome, &expected).is_err());
        assert!(b.state.encode_secret().unwrap() == before);
    }
    b.state = roster_join(&b.state, &GROUP, &welcome, &[a.pin(), c.pin()])
        .unwrap()
        .prepared
        .next;

    // A Commit adding D is rejected when B expects only A and C.
    let mut d = Member::new(4);
    let added = roster_add(&a.state, &GROUP, &[d.invite()]).unwrap();
    let commit = added.prepared.wire.clone().unwrap();
    let before = b.state.encode_secret().unwrap();
    assert!(matches!(
        roster_receive_control(&b.state, &GROUP, &commit, &[a.pin(), c.pin()]),
        Err(Error::UnexpectedMembers)
    ));
    assert!(b.state.encode_secret().unwrap() == before);
}

#[test]
fn invalid_rosters_and_group_ids_are_rejected() {
    let mut a = Member::new(1);
    let mut b = Member::new(2);
    let mut same_account = Member {
        state: Snapshot::bootstrap(
            &CredentialBinding {
                environment: 1,
                account: [2; 16],
                device: [77; 16],
                identity_epoch: 1,
            }
            .encode()
            .unwrap(),
        )
        .unwrap(),
    };
    let mut own_account = Member {
        state: Snapshot::bootstrap(
            &CredentialBinding {
                environment: 1,
                account: [1; 16],
                device: [78; 16],
                identity_epoch: 1,
            }
            .encode()
            .unwrap(),
        )
        .unwrap(),
    };
    let mut other_env = Member {
        state: Snapshot::bootstrap(
            &CredentialBinding {
                environment: 2,
                account: [5; 16],
                device: [79; 16],
                identity_epoch: 1,
            }
            .encode()
            .unwrap(),
        )
        .unwrap(),
    };
    assert!(roster_open(&a.state, &GROUP, &[]).is_err(), "no members");
    assert!(
        roster_open(&a.state, &GROUP, &[b.invite(), same_account.invite()]).is_err(),
        "duplicate account"
    );
    assert!(
        roster_open(&a.state, &GROUP, &[own_account.invite()]).is_err(),
        "own account"
    );
    assert!(
        roster_open(&a.state, &GROUP, &[other_env.invite()]).is_err(),
        "other environment"
    );
    assert!(
        roster_open(&a.state, &[0; 16], &[b.invite()]).is_err(),
        "zero group id"
    );
    assert!(
        roster_open(&a.state, &[1; 15], &[b.invite()]).is_err(),
        "short group id"
    );
    // A KeyPackage presented for someone else's pin is rejected.
    let mut c = Member::new(3);
    let mut forged = c.invite();
    forged.member = b.pin();
    assert!(roster_open(&a.state, &GROUP, &[forged]).is_err());
    // The id is taken once a roster group exists, also for the pairwise path.
    let opened = roster_open(&a.state, &GROUP, &[b.invite()]).unwrap();
    a.state = opened.prepared.next;
    assert!(roster_open(&a.state, &GROUP, &[c.invite()]).is_err());
    let package = evaluate(&c.state, Operation::KeyPackage).unwrap();
    assert!(evaluate_pinned(
        &a.state,
        Operation::Open {
            group_id: GROUP.to_vec(),
            peer_identity: c.pin().identity,
            key_package: package.wire.unwrap()
        },
        &c.pin().signature_public,
    )
    .is_err());
}

#[test]
fn own_commits_merge_or_clear_and_pending_blocks_a_second_change() {
    let (mut a, mut b, c) = three();
    let mut d = Member::new(4);
    let added = roster_add(&a.state, &GROUP, &[d.invite()]).unwrap();
    assert!(
        roster_add(&added.prepared.next, &GROUP, &[Member::new(5).invite()]).is_err(),
        "pending Commit"
    );
    assert!(
        roster_send(&added.prepared.next, &GROUP, b"x").is_err(),
        "pending Commit"
    );
    // Cleared: roster unchanged and sending works again.
    a.state = roster_clear(&added.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    let wire = send(&mut a, b"still three");
    assert!(receive(&mut b, &wire).1 == b"still three");
    let _ = c;
    // A created group whose first Commit was rejected disappears.
    let mut e = Member::new(6);
    let mut f = Member::new(7);
    let opened = roster_open(&e.state, &[9; 16], &[f.invite()]).unwrap();
    let cleared = roster_clear(&opened.prepared.next, &[9; 16]).unwrap();
    assert!(cleared.prepared.next.rosters.is_empty());
    e.state = cleared.prepared.next;
    assert!(
        roster_open(&e.state, &[9; 16], &[f.invite()]).is_ok(),
        "id is free again"
    );
}

#[test]
fn key_update_advances_the_epoch_for_everyone() {
    let (mut a, mut b, mut c) = three();
    let updated = roster_update(&b.state, &GROUP).unwrap();
    let commit = updated.prepared.wire.clone().unwrap();
    b.state = roster_merge(&updated.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    let (a_expected, b_expected, c_expected) = {
        let everyone = [&a, &b, &c];
        (
            others(&everyone, &a),
            others(&everyone, &b),
            others(&everyone, &c),
        )
    };
    let got = roster_receive_control(&a.state, &GROUP, &commit, &a_expected).unwrap();
    assert!(got.prepared.epoch == Some(2) && got.sender == Some(b.pin().identity));
    a.state = got.prepared.next;
    c.state = roster_receive_control(&c.state, &GROUP, &commit, &c_expected)
        .unwrap()
        .prepared
        .next;
    let wire = send(&mut c, b"epoch two");
    assert!(receive(&mut a, &wire).1 == b"epoch two" && receive(&mut b, &wire).1 == b"epoch two");
    // Application messages are not accepted as control, and vice versa.
    let wire = send(&mut a, b"app");
    assert!(matches!(
        roster_receive_control(&b.state, &GROUP, &wire, &b_expected),
        Err(Error::UnsupportedControl)
    ));
}

#[test]
fn pairwise_only_states_keep_their_exact_encoding() {
    let state = Snapshot::bootstrap(&identity(1)).unwrap();
    let json = String::from_utf8(state.encode_secret().unwrap()).unwrap();
    assert!(!json.contains("rosters"));
    let decoded = Snapshot::decode_secret(json.as_bytes()).unwrap();
    assert!(decoded.encode_secret().unwrap() == json.as_bytes());
    // Roster pins round-trip through both codecs.
    let (a, _, _) = three();
    for bytes in [
        a.state.encode_secret().unwrap(),
        a.state.encode_compact_secret().unwrap(),
    ] {
        let back = Snapshot::decode_secret(&bytes).unwrap();
        assert!(back.rosters.len() == 1 && back.rosters[0].members.len() == 2);
    }
    // A tampered pin (unsorted members) is rejected on decode.
    let mut tampered = a.state.clone();
    Arc::make_mut(&mut tampered.rosters)[0].members.reverse();
    assert!(Snapshot::decode_secret(&tampered.encode_secret().unwrap()).is_err());
}

/// The `large-roster` feature must never leak into the default build.
#[cfg(not(feature = "large-roster"))]
#[test]
fn default_budgets_are_unchanged() {
    assert_eq!(MAX_ROSTER_MEMBERS, 1000);
    assert_eq!(MAX_WIRE, 1024 * 1024);
    assert_eq!(MAX_ROSTER_WIRE, 4 * 1024 * 1024);
    assert_eq!(MAX_SNAPSHOT, 64 * 1024 * 1024);
}

/// Members with distinct accounts beyond the 255 of `Member::new`.
fn numbered(number: u32) -> Member {
    let mut account = [0x5a; 16];
    account[..4].copy_from_slice(&number.to_be_bytes());
    let mut device = [0xa5; 16];
    device[..4].copy_from_slice(&number.to_be_bytes());
    let identity = CredentialBinding {
        environment: 1,
        account,
        device,
        identity_epoch: 1,
    }
    .encode()
    .unwrap();
    Member {
        state: Snapshot::bootstrap(&identity).unwrap(),
    }
}

/// Runs `work` on every item, on a few threads (debug builds are slow).
fn in_parallel<T: Send>(items: &mut [T], work: impl Fn(usize, &mut T) + Sync) {
    let chunk = items.len().div_ceil(6).max(1);
    std::thread::scope(|scope| {
        for (start, part) in items.chunks_mut(chunk).enumerate() {
            let work = &work;
            scope.spawn(move || {
                for (offset, item) in part.iter_mut().enumerate() {
                    work(start * chunk + offset, item);
                }
            });
        }
    });
}

/// The largest allowed group, everybody invited by one Commit: the largest Commit and
/// Welcome there are. Sizes are printed (no key material).
#[cfg(not(feature = "large-roster"))]
#[test]
fn a_thousand_members_fit_the_roster_wire_limit() {
    let mut creator = numbered(1);
    let mut invited: Vec<Option<(Member, RosterInvite)>> = (2..=1000).map(|_| None).collect();
    in_parallel(&mut invited, |index, slot| {
        let mut member = numbered(index as u32 + 2);
        let invite = member.invite();
        *slot = Some((member, invite));
    });
    let (mut people, invites): (Vec<Member>, Vec<RosterInvite>) =
        invited.into_iter().flatten().unzip();
    let mut expected: Vec<RosterMember> = invites
        .iter()
        .take(invites.len() - 1)
        .map(|invite| invite.member.clone())
        .collect();
    expected.push(creator.pin());
    let opened = roster_open(&creator.state, &GROUP, &invites)
        .unwrap()
        .prepared;
    let (commit, welcome) = (opened.wire.unwrap(), opened.welcome.unwrap());
    eprintln!(
        "roster-size members=1000 commit={} welcome={}",
        commit.len(),
        welcome.len()
    );
    for wire in [&commit, &welcome] {
        assert!(wire.len() > MAX_WIRE && wire.len() < MAX_ROSTER_WIRE * 3 / 4);
    }
    creator.state = roster_merge(&opened.next, &GROUP).unwrap().prepared.next;
    assert!(
        roster_add(&creator.state, &GROUP, &[numbered(1001).invite()]).is_err(),
        "1001st member"
    );

    // The last member joins; both directions work and stay small.
    let mut last = people.pop().unwrap();
    last.state = roster_join(&last.state, &GROUP, &welcome, &expected)
        .unwrap()
        .prepared
        .next;
    for (from, to) in [(0, 1), (1, 0)] {
        let states = [creator.state.clone(), last.state.clone()];
        let sent = roster_send(&states[from], &GROUP, b"hello")
            .unwrap()
            .prepared;
        let wire = sent.wire.unwrap();
        assert!(wire.len() < 1024);
        let got = roster_receive(&states[to], &GROUP, &wire).unwrap();
        assert!(got.prepared.plaintext.as_deref() == Some(b"hello"));
    }

    // A key update is a Commit above 1 MiB while nobody else has updated yet.
    let updated = roster_update(&creator.state, &GROUP).unwrap().prepared;
    let update = updated.wire.unwrap();
    assert!(update.len() > MAX_WIRE && update.len() < MAX_ROSTER_WIRE);
    creator.state = roster_merge(&updated.next, &GROUP).unwrap().prepared.next;
    last.state = roster_receive_control(&last.state, &GROUP, &update, &expected)
        .unwrap()
        .prepared
        .next;
    let secret = |state: &Snapshot| {
        export_secret_in_group(state, &GROUP, "Chrono test exporter v1", b"thousand", 32).unwrap()
    };
    assert!(secret(&creator.state) == secret(&last.state));
}

/// The larger bound is for Commits and Welcomes only, and it is a bound.
#[test]
fn only_roster_commits_and_welcomes_may_exceed_one_mebibyte() {
    let (a, b, c) = three();
    let everybody = [&a, &b, &c];
    let sent = roster_send(&a.state, &GROUP, b"hello").unwrap().prepared;
    let mut long = sent.wire.unwrap();
    long.resize(MAX_WIRE + 1, 0);
    assert!(matches!(
        roster_receive(&b.state, &GROUP, &long),
        Err(Error::InvalidInput)
    ));
    // Padding after a message is never accepted, whatever its size.
    assert!(roster_receive_control(&b.state, &GROUP, &long, &others(&everybody, &b)).is_err());
    let huge = vec![0; MAX_ROSTER_WIRE + 1];
    assert!(matches!(
        roster_receive_control(&b.state, &GROUP, &huge, &others(&everybody, &b)),
        Err(Error::InvalidInput)
    ));
    let newcomer = Member::new(9);
    assert!(matches!(
        roster_join(&newcomer.state, &[43; 16], &huge, &[a.pin()]),
        Err(Error::InvalidInput)
    ));
    assert!(matches!(
        roster_send(&a.state, &GROUP, &vec![0; MAX_BODY + 1]),
        Err(Error::InvalidInput)
    ));
}

/// JSON size of a member's state after everybody has updated its key and has written
/// in the current and in every kept past epoch, with messages lost on the way.
fn busy_state_len(members: u32) -> usize {
    let mut people: Vec<Member> = (1..=members).map(numbered).collect();
    let invites: Vec<RosterInvite> = people.iter_mut().skip(1).map(Member::invite).collect();
    let pins: Vec<RosterMember> = people.iter().map(Member::pin).collect();
    let except = |index: usize| -> Vec<RosterMember> {
        let mut rest = pins.clone();
        rest.remove(index);
        rest
    };
    let opened = roster_open(&people[0].state, &GROUP, &invites)
        .unwrap()
        .prepared;
    let welcome = opened.welcome.unwrap();
    people[0].state = roster_merge(&opened.next, &GROUP).unwrap().prepared.next;
    for (index, member) in people.iter_mut().enumerate().skip(1) {
        member.state = roster_join(&member.state, &GROUP, &welcome, &except(index))
            .unwrap()
            .prepared
            .next;
    }
    for updater in 0..people.len() {
        let updated = roster_update(&people[updater].state, &GROUP)
            .unwrap()
            .prepared;
        let commit = updated.wire.unwrap();
        in_parallel(&mut people, |index, member| {
            member.state = if index == updater {
                roster_merge(&updated.next, &GROUP)
            } else {
                roster_receive_control(&member.state, &GROUP, &commit, &except(index))
            }
            .unwrap()
            .prepared
            .next;
        });
        if updater + MAX_PAST_EPOCHS + 1 < people.len() {
            continue;
        }
        // Everybody writes; the reader gets only the sixth message of each.
        let mut wires = vec![Vec::new(); people.len()];
        let mut writers: Vec<_> = people.iter_mut().zip(wires.iter_mut()).skip(1).collect();
        in_parallel(&mut writers, |_, (member, wire)| {
            for _ in 0..6 {
                let sent = roster_send(&member.state, &GROUP, b"busy")
                    .unwrap()
                    .prepared;
                member.state = sent.next;
                **wire = sent.wire.unwrap();
            }
        });
        for wire in &wires[1..] {
            people[0].state = roster_receive(&people[0].state, &GROUP, wire)
                .unwrap()
                .prepared
                .next;
        }
    }
    let pending = roster_update(&people[0].state, &GROUP).unwrap();
    pending.prepared.next.encode_secret().unwrap().len()
}

/// A state above `MAX_SNAPSHOT` could not receive any more, so a busy group of the
/// allowed size must leave room. The size grows in proportion to the members.
#[cfg(not(feature = "large-roster"))]
#[test]
fn the_state_of_a_busy_group_of_the_largest_size_leaves_room() {
    let (small, large) = (busy_state_len(12), busy_state_len(24));
    let per_member = (large - small).div_ceil(12);
    let largest = small + per_member * (MAX_ROSTER_MEMBERS - 12);
    eprintln!("roster-state members=24 json={large} per-member={per_member} at-1000={largest}");
    assert!(largest < MAX_SNAPSHOT * 3 / 4);
}

/// Dummy group call over a roster group: per-sender media keys from the MLS
/// exporter (label, context = call id ‖ sender identity), AES-128-GCM frames.
/// Logs only outcomes (epochs, counts, booleans) — never key bytes.
#[test]
fn dummy_group_call_keys_follow_the_roster_and_the_epoch() {
    use openmls_rust_crypto::RustCrypto;
    use openmls_traits::{crypto::OpenMlsCrypto, types::AeadType};
    const LABEL: &str = "Chrono test group call v1";
    const CALL: [u8; 16] = [0xca; 16];
    let crypto = RustCrypto::default();
    let key = |m: &Member, sender: &RosterMember| -> (Vec<u8>, u64) {
        let mut context = CALL.to_vec();
        context.extend_from_slice(&sender.identity);
        export_secret_in_group(&m.state, &GROUP, LABEL, &context, 16).unwrap()
    };
    let nonce = |frame: u8| [frame; 12];
    let seal = |k: &[u8], frame: u8, body: &[u8]| {
        crypto
            .aead_encrypt(AeadType::Aes128Gcm, k, body, &nonce(frame), &CALL)
            .unwrap()
    };
    let open = |k: &[u8], frame: u8, ct: &[u8]| {
        crypto
            .aead_decrypt(AeadType::Aes128Gcm, k, ct, &nonce(frame), &CALL)
            .ok()
    };
    let name = |m: &Member| {
        format!(
            "account{:02x}",
            CredentialBinding::decode(&m.pin().identity)
                .unwrap()
                .account[0]
        )
    };

    // One call round: every member sends a frame with its own key; every other member decrypts it with its derived copy.
    let round = |members: &[&Member], label: &str| {
        let mut delivered = 0;
        for sender in members {
            let (own, epoch) = key(sender, &sender.pin());
            let frame = seal(&own, 1, format!("frame from {}", name(sender)).as_bytes());
            for receiver in members.iter().filter(|r| r.pin() != sender.pin()) {
                let (copy, receiver_epoch) = key(receiver, &sender.pin());
                assert!(
                    copy == own && receiver_epoch == epoch,
                    "receivers derive the sender's key"
                );
                assert!(open(&copy, 1, &frame).is_some());
                delivered += 1;
            }
            // Keys are per sender: another sender's key does not open this frame.
            if let Some(other) = members.iter().find(|r| r.pin() != sender.pin()) {
                assert!(open(&key(sender, &other.pin()).0, 1, &frame).is_none());
            }
            eprintln!(
                "group-call {label} epoch={epoch} sender={} decrypted_by={}",
                name(sender),
                members.len() - 1
            );
        }
        assert!(delivered == members.len() * (members.len() - 1));
        eprintln!(
            "group-call {label} members={} frames_delivered={delivered} all_keys_agree=true",
            members.len()
        );
    };

    let (mut a, mut b, mut c) = three();
    round(&[&a, &b, &c], "start");
    let (old_c_key, old_epoch) = key(&c, &c.pin());

    // D joins mid-call: the epoch advances, so every sender key changes.
    let mut d = Member::new(4);
    let added = roster_add(&a.state, &GROUP, &[d.invite()]).unwrap();
    let (commit, welcome) = (
        added.prepared.wire.clone().unwrap(),
        added.prepared.welcome.clone().unwrap(),
    );
    a.state = roster_merge(&added.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    let (b_exp, c_exp, d_exp) = {
        let all = [&a, &b, &c, &d];
        (others(&all, &b), others(&all, &c), others(&all, &d))
    };
    b.state = roster_receive_control(&b.state, &GROUP, &commit, &b_exp)
        .unwrap()
        .prepared
        .next;
    c.state = roster_receive_control(&c.state, &GROUP, &commit, &c_exp)
        .unwrap()
        .prepared
        .next;
    d.state = roster_join(&d.state, &GROUP, &welcome, &d_exp)
        .unwrap()
        .prepared
        .next;
    let (new_c_key, new_epoch) = key(&c, &c.pin());
    assert!(new_epoch == old_epoch + 1 && new_c_key != old_c_key);
    eprintln!(
        "group-call add member=account04 epoch {old_epoch}->{new_epoch} sender_keys_changed=true"
    );
    round(&[&a, &b, &c, &d], "after-add");

    // C is removed mid-call: C gets `removed`, cannot derive the new keys, and its last key opens no new frame.
    let (c_last_key_for_a, _) = key(&c, &a.pin());
    let removed = roster_remove(&a.state, &GROUP, &[c.pin()]).unwrap();
    let commit = removed.prepared.wire.clone().unwrap();
    a.state = roster_merge(&removed.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    let (b_exp, d_exp) = {
        let all = [&a, &b, &d];
        (others(&all, &b), others(&all, &d))
    };
    b.state = roster_receive_control(&b.state, &GROUP, &commit, &b_exp)
        .unwrap()
        .prepared
        .next;
    d.state = roster_receive_control(&d.state, &GROUP, &commit, &d_exp)
        .unwrap()
        .prepared
        .next;
    let gone = roster_receive_control(&c.state, &GROUP, &commit, &[]).unwrap();
    assert!(gone.removed);
    c.state = gone.prepared.next;
    round(&[&a, &b, &d], "after-remove");
    let (a_key, epoch) = key(&a, &a.pin());
    let frame = seal(&a_key, 2, b"frame after C left");
    let c_can_derive = {
        let mut context = CALL.to_vec();
        context.extend_from_slice(&a.pin().identity);
        export_secret_in_group(&c.state, &GROUP, LABEL, &context, 16).is_ok()
    };
    let c_old_key_opens = open(&c_last_key_for_a, 2, &frame).is_some();
    assert!(!c_can_derive && !c_old_key_opens);
    eprintln!("group-call remove member=account03 epoch={epoch} removed_member_notified=true removed_can_derive={c_can_derive} removed_old_key_opens_new_frame={c_old_key_opens}");
}

/// A member who joined by Welcome can add others: its Welcome must carry the
/// ratchet tree, as the creator's does (the join keeps `use_ratchet_tree_extension`).
#[test]
fn a_member_who_joined_by_welcome_can_add_a_member_who_then_joins() {
    let (mut a, mut b, mut c) = three();
    let mut d = Member::new(4);
    let added = roster_add(&b.state, &GROUP, &[d.invite()]).unwrap();
    let (commit, welcome) = (
        added.prepared.wire.clone().unwrap(),
        added.prepared.welcome.clone().unwrap(),
    );
    b.state = roster_merge(&added.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    let everyone = [&a, &b, &c, &d];
    let (a_expected, c_expected, d_expected) = (
        others(&everyone, &a),
        others(&everyone, &c),
        others(&everyone, &d),
    );
    a.state = roster_receive_control(&a.state, &GROUP, &commit, &a_expected)
        .unwrap()
        .prepared
        .next;
    c.state = roster_receive_control(&c.state, &GROUP, &commit, &c_expected)
        .unwrap()
        .prepared
        .next;
    d.state = roster_join(&d.state, &GROUP, &welcome, &d_expected)
        .unwrap()
        .prepared
        .next;
    let wire = send(&mut d, b"hello from d");
    for member in [&mut a, &mut b, &mut c] {
        assert!(receive(member, &wire).1 == b"hello from d");
    }
    // D itself joined by Welcome; the member it adds can join as well.
    let mut e = Member::new(5);
    let added = roster_add(&d.state, &GROUP, &[e.invite()]).unwrap();
    let welcome = added.prepared.welcome.clone().unwrap();
    d.state = roster_merge(&added.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    let all = [&a, &b, &c, &d, &e];
    let e_expected = others(&all, &e);
    e.state = roster_join(&e.state, &GROUP, &welcome, &e_expected)
        .unwrap()
        .prepared
        .next;
    let wire = send(&mut e, b"hello from e");
    assert!(receive(&mut d, &wire).1 == b"hello from e");
}

/// States joined before the fix stored a join config without the ratchet tree
/// extension. `roster_add` upgrades it in the same atomic operation; the creator's
/// configuration already equals the join configuration and is left as is.
#[test]
fn roster_add_upgrades_a_join_config_stored_by_earlier_versions() {
    let (mut a, mut b, mut c) = three();
    assert!(stored_join_config(&a.state, &GROUP).unwrap() == join_config());
    assert!(stored_join_config(&b.state, &GROUP).unwrap() == join_config());
    let legacy = MlsGroupJoinConfig::builder()
        .wire_format_policy(PURE_CIPHERTEXT_WIRE_FORMAT_POLICY)
        .build();
    assert!(legacy != join_config());
    b.state = with_stored_join_config(&b.state, &GROUP, &legacy).unwrap();
    // The legacy state survives an encode/decode round trip before the add.
    b.state = Snapshot::decode_secret(&b.state.encode_secret().unwrap()).unwrap();
    assert!(stored_join_config(&b.state, &GROUP).unwrap() == legacy);

    // A failed add leaves the caller's state, including the stored config, unchanged.
    let mut bad = Member::new(4).invite();
    bad.key_package = vec![1, 2, 3];
    assert!(roster_add(&b.state, &GROUP, &[bad]).is_err());
    assert!(stored_join_config(&b.state, &GROUP).unwrap() == legacy);

    let mut d = Member::new(4);
    let added = roster_add(&b.state, &GROUP, &[d.invite()]).unwrap();
    let (commit, welcome) = (
        added.prepared.wire.clone().unwrap(),
        added.prepared.welcome.clone().unwrap(),
    );
    b.state = roster_merge(&added.prepared.next, &GROUP)
        .unwrap()
        .prepared
        .next;
    assert!(stored_join_config(&b.state, &GROUP).unwrap() == join_config());
    let everyone = [&a, &b, &c, &d];
    let (a_expected, c_expected, d_expected) = (
        others(&everyone, &a),
        others(&everyone, &c),
        others(&everyone, &d),
    );
    a.state = roster_receive_control(&a.state, &GROUP, &commit, &a_expected)
        .unwrap()
        .prepared
        .next;
    c.state = roster_receive_control(&c.state, &GROUP, &commit, &c_expected)
        .unwrap()
        .prepared
        .next;
    d.state = roster_join(&d.state, &GROUP, &welcome, &d_expected)
        .unwrap()
        .prepared
        .next;
    let wire = send(&mut b, b"after upgrade");
    for member in [&mut a, &mut c, &mut d] {
        assert!(receive(member, &wire).1 == b"after upgrade");
    }
}

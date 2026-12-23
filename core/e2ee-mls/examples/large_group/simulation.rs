/*
 * chrono-protocol
 * simulation.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/23.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! One roster group grown to `members` members, shared by the `large_group` example
//! and the `large_group` test.
//!
//! Every member has its own identity key and KeyPackage. The creator adds them in
//! batches; one Commit that adds everybody costs time quadratic in its size. The
//! checked receivers are spread over all batches: each joins from the Welcome of its
//! own batch, processes every later Commit and must end in the creator's epoch with
//! the creator's keys. Fresh dummy identities only. Lines printed here contain counts,
//! sizes, times and outcomes, never keys, plaintext, state or exporter output.
use chrono_protocol_mls::{
    binding::CredentialBinding, evaluate, export_secret_in_group, roster::*, Error, Operation,
    Snapshot,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

const GROUP: [u8; 16] = [42; 16];
const EXPORT_LABEL: &str = "Chrono test exporter v1";

pub struct Plan {
    /// Members of the finished group, including the creator.
    pub members: usize,
    /// Members added by one Commit.
    pub batch: usize,
    /// Members that really join and decrypt.
    pub receivers: usize,
    /// Worker threads.
    pub threads: usize,
}

/// What was checked, for the caller's assertions.
pub struct Outcome {
    pub members: usize,
    pub commits: usize,
    pub receivers: usize,
    pub epoch: u64,
}

struct Batch {
    commit: Vec<u8>,
    welcome: Vec<u8>,
    /// Members of the group after this batch.
    size: usize,
}

struct Receiver {
    index: usize,
    state: Snapshot,
}

fn identity(index: usize) -> Vec<u8> {
    let number = u32::try_from(index + 1).unwrap().to_be_bytes();
    let mut account = [0x5a; 16];
    account[..4].copy_from_slice(&number);
    let mut device = [0xa5; 16];
    device[..4].copy_from_slice(&number);
    CredentialBinding {
        environment: 1,
        account,
        device,
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}

fn pin(state: &Snapshot) -> RosterMember {
    let (identity, public) = state.public_identity();
    RosterMember {
        identity: identity.to_vec(),
        signature_public: public.to_vec(),
    }
}

/// Everybody among the first `size` members except `index`.
fn others(pins: &[RosterMember], size: usize, index: usize) -> Vec<RosterMember> {
    pins[..size]
        .iter()
        .enumerate()
        .filter(|(other, _)| *other != index)
        .map(|(_, pin)| pin.clone())
        .collect()
}

/// Runs `work` for every item on `threads` threads, keeping the order.
fn parallel<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    work: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let mut results: Vec<(usize, R)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(index) else {
                            return done;
                        };
                        done.push((index, work(item)));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect()
    });
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// Members to check: the first and last of every batch, then an even spread inside it.
fn receiver_indexes(plan: &Plan) -> Vec<usize> {
    let batches = (plan.members - 1).div_ceil(plan.batch);
    let per_batch = plan.receivers.div_ceil(batches).max(2);
    let mut indexes = std::collections::BTreeSet::new();
    for batch in 0..batches {
        let first = 1 + batch * plan.batch;
        let last = (first + plan.batch - 1).min(plan.members - 1);
        for step in 0..per_batch {
            indexes.insert(first + (last - first) * step / (per_batch - 1));
        }
    }
    indexes.into_iter().collect()
}

/// Every receiver processes one Commit that leaves the roster at `expected_of(index)`.
fn deliver_commit(
    receivers: &mut [Receiver],
    threads: usize,
    commit: &[u8],
    pins: &[RosterMember],
    size: usize,
) {
    let next = parallel(receivers, threads, |receiver| {
        roster_receive_control(
            &receiver.state,
            &GROUP,
            commit,
            &others(pins, size, receiver.index),
        )
        .unwrap()
        .prepared
        .next
    });
    for (receiver, state) in receivers.iter_mut().zip(next) {
        receiver.state = state;
    }
}

/// Every receiver except the sender decrypts `wire` and sees the right sender.
fn deliver_message(
    receivers: &mut [Receiver],
    threads: usize,
    wire: &[u8],
    sender: &RosterMember,
    body: &[u8],
) -> usize {
    let next = parallel(receivers, threads, |receiver| {
        if pin(&receiver.state) == *sender {
            return None;
        }
        let got = roster_receive(&receiver.state, &GROUP, wire).unwrap();
        assert!(got.sender.as_deref() == Some(sender.identity.as_slice()));
        assert!(got.prepared.plaintext.as_deref() == Some(body));
        Some(got.prepared.next)
    });
    let mut read = 0;
    for (receiver, state) in receivers.iter_mut().zip(next) {
        if let Some(state) = state {
            receiver.state = state;
            read += 1;
        }
    }
    read
}

fn export(state: &Snapshot) -> (Vec<u8>, u64) {
    export_secret_in_group(state, &GROUP, EXPORT_LABEL, b"large group", 32).unwrap()
}

/// All receivers hold the creator's epoch and derive the creator's exporter secret.
fn assert_same_epoch_and_secret(creator: &Snapshot, receivers: &[Receiver], threads: usize) -> u64 {
    let expected = export(creator);
    let equal = parallel(receivers, threads, |receiver| {
        export(&receiver.state) == expected
    });
    // Not assert_eq!: a failure must not print the secrets.
    assert!(equal.iter().all(|same| *same), "exporter secret differs");
    expected.1
}

pub fn run(plan: &Plan) -> Outcome {
    assert!(plan.members >= 4 && plan.members <= MAX_ROSTER_MEMBERS && plan.batch >= 2);
    let threads = plan.threads.max(1);
    println!(
        "large-group start members={} batch={} threads={threads} suite=0x0010",
        plan.members, plan.batch
    );

    let clock = Instant::now();
    let indexes: Vec<usize> = (0..plan.members).collect();
    let mut people: Vec<(Snapshot, Option<Vec<u8>>)> = parallel(&indexes, threads, |index| {
        let state = Snapshot::bootstrap(&identity(*index)).unwrap();
        if *index == 0 {
            return (state, None);
        }
        let prepared = evaluate(&state, Operation::KeyPackage).unwrap();
        (prepared.next, prepared.wire)
    });
    let pins: Vec<RosterMember> = people.iter().map(|(state, _)| pin(state)).collect();
    let distinct: std::collections::BTreeSet<_> =
        pins.iter().map(|pin| &pin.signature_public).collect();
    assert_eq!(distinct.len(), plan.members, "every member has its own key");
    println!(
        "large-group identities={} distinct-keys={} ms={}",
        pins.len(),
        distinct.len(),
        clock.elapsed().as_millis()
    );

    // The creator adds everybody else, batch by batch.
    let mut creator = people[0].0.clone();
    let mut batches: Vec<Batch> = Vec::new();
    let added: Vec<usize> = (1..plan.members).collect();
    for chunk in added.chunks(plan.batch) {
        let clock = Instant::now();
        let invites: Vec<RosterInvite> = chunk
            .iter()
            .map(|index| RosterInvite {
                member: pins[*index].clone(),
                key_package: people[*index].1.take().unwrap(),
            })
            .collect();
        let prepared = if batches.is_empty() {
            roster_open(&creator, &GROUP, &invites)
        } else {
            roster_add(&creator, &GROUP, &invites)
        }
        .unwrap()
        .prepared;
        creator = roster_merge(&prepared.next, &GROUP).unwrap().prepared.next;
        let batch = Batch {
            commit: prepared.wire.unwrap(),
            welcome: prepared.welcome.unwrap(),
            size: chunk[chunk.len() - 1] + 1,
        };
        println!(
            "large-group commit={} members={} commit-bytes={} welcome-bytes={} ms={}",
            batches.len() + 1,
            batch.size,
            batch.commit.len(),
            batch.welcome.len(),
            clock.elapsed().as_millis()
        );
        batches.push(batch);
    }

    // One more member than the budget allows is refused.
    if plan.members == MAX_ROSTER_MEMBERS {
        let extra = Snapshot::bootstrap(&identity(plan.members)).unwrap();
        let prepared = evaluate(&extra, Operation::KeyPackage).unwrap();
        let invite = RosterInvite {
            member: pin(&extra),
            key_package: prepared.wire.unwrap(),
        };
        assert!(matches!(
            roster_add(&creator, &GROUP, &[invite]),
            Err(Error::InvalidInput)
        ));
        println!("large-group member={} refused=true", plan.members + 1);
    }

    // Receivers join from their own Welcome and follow every later Commit.
    let clock = Instant::now();
    let chosen = receiver_indexes(plan);
    let mut receivers = parallel(&chosen, threads, |index| {
        let own = (index - 1) / plan.batch;
        let batch = &batches[own];
        let mut state = roster_join(
            &people[*index].0,
            &GROUP,
            &batch.welcome,
            &others(&pins, batch.size, *index),
        )
        .unwrap()
        .prepared
        .next;
        for later in &batches[own + 1..] {
            state = roster_receive_control(
                &state,
                &GROUP,
                &later.commit,
                &others(&pins, later.size, *index),
            )
            .unwrap()
            .prepared
            .next;
        }
        Receiver {
            index: *index,
            state,
        }
    });
    drop(people);
    let epoch = assert_same_epoch_and_secret(&creator, &receivers, threads);
    println!(
        "large-group joined={} epoch={epoch} roster-equal=true exporter-equal=true ms={}",
        receivers.len(),
        clock.elapsed().as_millis()
    );

    // Creator to everybody, then a member in the middle to everybody.
    let clock = Instant::now();
    let sent = roster_send(&creator, &GROUP, b"from the creator")
        .unwrap()
        .prepared;
    let send_time = clock.elapsed();
    creator = sent.next;
    let wire = sent.wire.unwrap();
    let mut tampered = wire.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 1;
    assert!(roster_receive(&receivers[0].state, &GROUP, &tampered).is_err());
    let clock = Instant::now();
    let read = deliver_message(
        &mut receivers,
        threads,
        &wire,
        &pins[0],
        b"from the creator",
    );
    assert_eq!(read, receivers.len());
    println!(
        "large-group message=creator wire-bytes={} send-ms={} read-by={read} tampered-refused=true all-receive-ms={}",
        wire.len(),
        send_time.as_millis(),
        clock.elapsed().as_millis()
    );

    let middle = receivers.len() / 2;
    let sent = roster_send(&receivers[middle].state, &GROUP, b"from a member")
        .unwrap()
        .prepared;
    receivers[middle].state = sent.next;
    let sender = pins[receivers[middle].index].clone();
    let wire = sent.wire.unwrap();
    let got = roster_receive(&creator, &GROUP, &wire).unwrap();
    assert!(got.prepared.plaintext.as_deref() == Some(b"from a member"));
    creator = got.prepared.next;
    let read = 1 + deliver_message(&mut receivers, threads, &wire, &sender, b"from a member");
    println!(
        "large-group message=member-{} read-by={read}",
        receivers[middle].index + 1
    );

    // A member's own key update (post-compromise security) reaches everybody.
    let clock = Instant::now();
    let before = export(&creator);
    let updated = roster_update(&receivers[middle].state, &GROUP)
        .unwrap()
        .prepared;
    let commit = updated.wire.unwrap();
    let updated_state = roster_merge(&updated.next, &GROUP).unwrap().prepared.next;
    let mut updater = receivers.remove(middle);
    updater.state = updated_state;
    creator = roster_receive_control(&creator, &GROUP, &commit, &others(&pins, plan.members, 0))
        .unwrap()
        .prepared
        .next;
    deliver_commit(&mut receivers, threads, &commit, &pins, plan.members);
    receivers.insert(middle, updater);
    let epoch = assert_same_epoch_and_secret(&creator, &receivers, threads);
    assert!(export(&creator) != before, "the update changes the keys");
    println!(
        "large-group update=member-{} epoch={epoch} commit-bytes={} exporter-changed=true ms={}",
        receivers[middle].index + 1,
        commit.len(),
        clock.elapsed().as_millis()
    );

    // The last member is removed: it cannot read what follows, everybody else can.
    let clock = Instant::now();
    let mut removed = receivers.pop().unwrap();
    assert_eq!(removed.index, plan.members - 1);
    let prepared = roster_remove(&creator, &GROUP, &[pins[removed.index].clone()])
        .unwrap()
        .prepared;
    let commit = prepared.wire.unwrap();
    creator = roster_merge(&prepared.next, &GROUP).unwrap().prepared.next;
    let size = plan.members - 1;
    deliver_commit(&mut receivers, threads, &commit, &pins, size);
    let epoch = assert_same_epoch_and_secret(&creator, &receivers, threads);
    let sent = roster_send(&creator, &GROUP, b"after the removal")
        .unwrap()
        .prepared;
    let wire = sent.wire.unwrap();
    assert!(roster_receive(&removed.state, &GROUP, &wire).is_err());
    let told = roster_receive_control(
        &removed.state,
        &GROUP,
        &commit,
        &others(&pins, size, removed.index),
    )
    .unwrap();
    assert!(told.removed);
    removed.state = told.prepared.next;
    assert!(roster_receive(&removed.state, &GROUP, &wire).is_err());
    let read = deliver_message(
        &mut receivers,
        threads,
        &wire,
        &pins[0],
        b"after the removal",
    );
    assert_eq!(read, receivers.len());
    println!(
        "large-group removed=member-{} epoch={epoch} commit-bytes={} removed-can-read=false read-by={read} ms={}",
        removed.index + 1,
        commit.len(),
        clock.elapsed().as_millis()
    );
    println!("large-group result=ok");

    Outcome {
        members: plan.members,
        commits: batches.len(),
        receivers: chosen.len(),
        epoch,
    }
}

/// Threads for the receivers: leaves two cores free, at most six (each holds a full tree).
pub fn default_threads() -> usize {
    std::thread::available_parallelism()
        .map_or(1, |cores| cores.get().saturating_sub(2).clamp(1, 6))
}

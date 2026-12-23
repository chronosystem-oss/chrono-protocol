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
//! batches; one Commit that adds everybody costs time quadratic in its size. The whole
//! traffic is made first. Then each checked receiver, spread over all batches, joins from
//! the Welcome of its own batch and replays everything that follows on its own; its state
//! is dropped when it is done, so memory depends on the threads and not on the receivers.
//! Fresh dummy identities only. Lines printed here contain counts, sizes, times and
//! outcomes, never keys, plaintext, state or exporter output.
use chrono_protocol_mls::{
    binding::CredentialBinding, evaluate, export_secret_in_group, roster::*, Error, Operation,
    Snapshot,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

const GROUP: [u8; 16] = [42; 16];
const EXPORT_LABEL: &str = "Chrono test exporter v1";
const FROM_CREATOR: &[u8] = b"from the creator";
const FROM_AUTHOR: &[u8] = b"from a member";
const AFTER_REMOVAL: &[u8] = b"after the removal";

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

/// Everything sent after the last batch, and what a member must derive on the way.
struct Traffic {
    from_creator: Vec<u8>,
    tampered: Vec<u8>,
    /// The member that writes and then updates its own key.
    author: usize,
    from_author: Vec<u8>,
    update: Vec<u8>,
    removal: Vec<u8>,
    after_removal: Vec<u8>,
    /// Exporter secret and epoch: all members added, key updated, last member removed.
    exports: [(Vec<u8>, u64); 3],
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

/// The state after a Commit that leaves the roster at the first `size` members.
fn follow(
    state: &Snapshot,
    commit: &[u8],
    pins: &[RosterMember],
    size: usize,
    index: usize,
) -> Snapshot {
    let got = roster_receive_control(state, &GROUP, commit, &others(pins, size, index)).unwrap();
    assert!(!got.removed);
    got.prepared.next
}

/// The state after joining from the Welcome of the member's own batch and following every
/// later batch.
fn join(
    own_state: &Snapshot,
    batches: &[Batch],
    batch: usize,
    pins: &[RosterMember],
    index: usize,
) -> Snapshot {
    let own = (index - 1) / batch;
    let joined = roster_join(
        own_state,
        &GROUP,
        &batches[own].welcome,
        &others(pins, batches[own].size, index),
    )
    .unwrap()
    .prepared
    .next;
    batches[own + 1..].iter().fold(joined, |state, later| {
        follow(&state, &later.commit, pins, later.size, index)
    })
}

/// Decrypts `wire` and checks who sent it.
fn read(state: &Snapshot, wire: &[u8], sender: &RosterMember, body: &[u8]) -> Snapshot {
    let got = roster_receive(state, &GROUP, wire).unwrap();
    assert!(got.sender.as_deref() == Some(sender.identity.as_slice()));
    assert!(got.prepared.plaintext.as_deref() == Some(body));
    got.prepared.next
}

fn export(state: &Snapshot) -> (Vec<u8>, u64) {
    export_secret_in_group(state, &GROUP, EXPORT_LABEL, b"large group", 32).unwrap()
}

/// Not assert_eq!: a failure must not print the secrets.
fn assert_export(state: &Snapshot, expected: &(Vec<u8>, u64)) {
    assert!(
        export(state) == *expected,
        "epoch or exporter secret differs"
    );
}

/// One member replays the traffic from its own Welcome to the end.
fn check_receiver(
    mut state: Snapshot,
    index: usize,
    batches: &[Batch],
    batch: usize,
    pins: &[RosterMember],
    traffic: &Traffic,
) {
    let author = &pins[traffic.author];
    state = join(&state, batches, batch, pins, index);
    assert_export(&state, &traffic.exports[0]);
    assert!(roster_receive(&state, &GROUP, &traffic.tampered).is_err());
    state = read(&state, &traffic.from_creator, &pins[0], FROM_CREATOR);
    state = read(&state, &traffic.from_author, author, FROM_AUTHOR);
    state = follow(&state, &traffic.update, pins, pins.len(), index);
    assert_export(&state, &traffic.exports[1]);

    let left = pins.len() - 1;
    if index == left {
        // The removed member cannot read on, before or after it learns of the removal.
        assert!(roster_receive(&state, &GROUP, &traffic.after_removal).is_err());
        let told =
            roster_receive_control(&state, &GROUP, &traffic.removal, &others(pins, left, index))
                .unwrap();
        assert!(told.removed);
        assert!(roster_receive(&told.prepared.next, &GROUP, &traffic.after_removal).is_err());
        return;
    }
    state = follow(&state, &traffic.removal, pins, left, index);
    assert_export(&state, &traffic.exports[2]);
    read(&state, &traffic.after_removal, &pins[0], AFTER_REMOVAL);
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

    // The traffic of the finished group. One member in the middle takes part in it.
    let clock = Instant::now();
    let chosen = receiver_indexes(plan);
    let author = chosen[chosen.len() / 2];
    let mut member = join(&people[author].0, &batches, plan.batch, &pins, author);
    let full = export(&creator);
    assert_export(&member, &full);

    let sent = roster_send(&creator, &GROUP, FROM_CREATOR)
        .unwrap()
        .prepared;
    creator = sent.next;
    let from_creator = sent.wire.unwrap();
    let mut tampered = from_creator.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 1;
    member = read(&member, &from_creator, &pins[0], FROM_CREATOR);

    let sent = roster_send(&member, &GROUP, FROM_AUTHOR).unwrap().prepared;
    member = sent.next;
    let from_author = sent.wire.unwrap();
    creator = read(&creator, &from_author, &pins[author], FROM_AUTHOR);

    // A member's own key update (post-compromise security).
    let updated = roster_update(&member, &GROUP).unwrap().prepared;
    let update = updated.wire.unwrap();
    member = roster_merge(&updated.next, &GROUP).unwrap().prepared.next;
    creator = follow(&creator, &update, &pins, plan.members, 0);
    let after_update = export(&creator);
    assert_export(&member, &after_update);
    assert!(after_update != full, "the update changes the keys");

    // The last member is removed.
    let left = plan.members - 1;
    let prepared = roster_remove(&creator, &GROUP, &[pins[left].clone()])
        .unwrap()
        .prepared;
    let removal = prepared.wire.unwrap();
    creator = roster_merge(&prepared.next, &GROUP).unwrap().prepared.next;
    member = follow(&member, &removal, &pins, left, author);
    let after_remove = export(&creator);
    assert_export(&member, &after_remove);
    assert!(after_remove != after_update, "the removal changes the keys");
    let sent = roster_send(&creator, &GROUP, AFTER_REMOVAL)
        .unwrap()
        .prepared;
    let after_removal = sent.wire.unwrap();
    read(&member, &after_removal, &pins[0], AFTER_REMOVAL);
    drop(member);
    let epoch = after_remove.1;
    println!(
        "large-group traffic author=member-{} message-bytes={} update-bytes={} removal-bytes={} epoch={epoch} ms={}",
        author + 1,
        from_creator.len(),
        update.len(),
        removal.len(),
        clock.elapsed().as_millis()
    );
    let traffic = Traffic {
        from_creator,
        tampered,
        author,
        from_author,
        update,
        removal,
        after_removal,
        exports: [full, after_update, after_remove],
    };

    // The author took part above; everybody else chosen replays the traffic alone.
    let clock = Instant::now();
    let replaying: Vec<usize> = chosen.iter().copied().filter(|i| *i != author).collect();
    assert!(replaying.contains(&left), "the removed member is checked");
    let done = AtomicUsize::new(0);
    parallel(&replaying, threads, |index| {
        check_receiver(
            people[*index].0.clone(),
            *index,
            &batches,
            plan.batch,
            &pins,
            &traffic,
        );
        let done = 1 + done.fetch_add(1, Ordering::Relaxed);
        if done.is_multiple_of(100) {
            println!(
                "large-group receivers={done} ms={}",
                clock.elapsed().as_millis()
            );
        }
    });
    let checked = 1 + done.load(Ordering::Relaxed);
    assert_eq!(checked, chosen.len());
    println!(
        "large-group joined={checked} epoch={epoch} roster-equal=true exporter-equal=true read-both-messages={checked} tampered-refused=true read-after-removal={} removed-can-read=false ms={}",
        checked - 1,
        clock.elapsed().as_millis()
    );
    println!("large-group result=ok");

    Outcome {
        members: plan.members,
        commits: batches.len(),
        receivers: checked,
        epoch,
    }
}

/// Threads for the receivers: leaves two cores free, at most six (each holds a full tree).
pub fn default_threads() -> usize {
    std::thread::available_parallelism()
        .map_or(1, |cores| cores.get().saturating_sub(2).clamp(1, 6))
}

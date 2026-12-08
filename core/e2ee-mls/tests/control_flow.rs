/*
 * chrono-protocol
 * control_flow.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Real MLS bytes, copy-on-write host persistence, deterministic opaque relay.
//! No HTTP/auth changes, MySQL, native SQLite, real concurrency or production keys.
//! Relay guards/CAS are modeled serially; these tests do not prove SQL isolation.

use chrono_protocol_mls::{evaluate, Error, Operation, Prepared, Snapshot};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
struct HostDb {
    state: Snapshot,
    history: Vec<Vec<u8>>,
    outbox: Vec<Vec<u8>>,
    protocol_applied: BTreeSet<u64>,
}

#[derive(Clone, Copy)]
enum FailAt {
    Never,
    AfterProviderPatch,
    BeforeCommit,
}

impl HostDb {
    fn new(identity: &[u8]) -> Self {
        Self {
            state: Snapshot::bootstrap(identity).unwrap(),
            history: vec![],
            outbox: vec![],
            protocol_applied: BTreeSet::new(),
        }
    }

    // This is an atomic host-transaction *model*. A failed staging copy is dropped.
    // The SDK has already evaluated on an overlay, never on `self.state`.
    fn commit(&mut self, prepared: Prepared, seq: Option<u64>, fail: FailAt) -> Result<(), Error> {
        if prepared.expected_revision != self.state.revision {
            return Err(Error::RevisionConflict);
        }
        let mut staged = self.clone();
        staged.state = prepared.next;
        if matches!(fail, FailAt::AfterProviderPatch) {
            return Err(Error::InjectedCommitFailure);
        }
        if let Some(body) = prepared.plaintext {
            staged.history.push(body);
        }
        if let Some(bytes) = prepared.wire {
            staged.outbox.push(bytes);
        }
        if let Some(bytes) = prepared.welcome {
            staged.outbox.push(bytes);
        }
        if let Some(value) = seq {
            staged.protocol_applied.insert(value);
        }
        // Re-open the complete durable snapshot after every successful operation.
        staged.state = Snapshot::decode_secret(&staged.state.encode_secret()?)?;
        if matches!(fail, FailAt::BeforeCommit) {
            return Err(Error::InjectedCommitFailure);
        }
        *self = staged;
        Ok(())
    }

    fn apply(&mut self, operation: Operation, seq: Option<u64>) {
        let prepared = evaluate(&self.state, operation).unwrap();
        self.commit(prepared, seq, FailAt::Never).unwrap();
    }

    fn own_echo(&mut self, seq: u64, bytes: &[u8]) {
        assert!(self.outbox.iter().any(|saved| saved == bytes));
        // No second decrypt of the sender's own application ciphertext.
        self.protocol_applied.insert(seq);
    }

    fn prefix(&self) -> u64 {
        let mut prefix = 0;
        while self.protocol_applied.contains(&(prefix + 1)) {
            prefix += 1;
        }
        prefix
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Open,
    Application,
    Commit,
}

#[derive(Clone)]
struct Event {
    seq: u64,
    kind: Kind,
    bytes: Vec<u8>,
    welcome: Option<Vec<u8>>,
}

#[derive(Clone)]
enum Attempt {
    Closed,
    Accepted {
        seq: u64,
        bytes: Vec<u8>,
        welcome: Option<Vec<u8>>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rejected {
    Closed,
    Conflict,
    SyncRequired,
    StaleEpoch,
    NotIssued,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CloseResult {
    Closed,
    AlreadyAccepted(u64),
}

// The serial event scheduler is the surrogate for a relay DB transaction/guard.
// It never decrypts, generates MLS state, or accepts a bare epoch as client truth.
#[derive(Default)]
struct Relay {
    epoch: u64,
    events: Vec<Event>,
    attempts: BTreeMap<(String, u32), Attempt>,
    logical_accepted: BTreeMap<String, u64>,
    issued: BTreeMap<&'static str, BTreeSet<u64>>,
    applied: BTreeMap<&'static str, BTreeSet<u64>>,
    transported: BTreeMap<&'static str, BTreeSet<u64>>,
}

impl Relay {
    fn head(&self) -> u64 {
        self.events.len() as u64
    }

    fn previous(
        &self,
        op: &str,
        attempt: u32,
        bytes: &[u8],
        welcome: &Option<Vec<u8>>,
    ) -> Result<Option<u64>, Rejected> {
        match self.attempts.get(&(op.to_owned(), attempt)) {
            Some(Attempt::Closed) => Err(Rejected::Closed),
            Some(Attempt::Accepted {
                seq,
                bytes: saved,
                welcome: saved_welcome,
            }) => {
                if saved == bytes && saved_welcome == welcome {
                    Ok(Some(*seq))
                } else {
                    Err(Rejected::Conflict)
                }
            }
            None if self.logical_accepted.contains_key(op) => Err(Rejected::Conflict),
            None => Ok(None),
        }
    }

    fn append(
        &mut self,
        op: &str,
        attempt: u32,
        kind: Kind,
        bytes: Vec<u8>,
        welcome: Option<Vec<u8>>,
    ) -> u64 {
        let seq = self.head() + 1;
        self.attempts.insert(
            (op.to_owned(), attempt),
            Attempt::Accepted {
                seq,
                bytes: bytes.clone(),
                welcome: welcome.clone(),
            },
        );
        self.logical_accepted.insert(op.to_owned(), seq);
        self.events.push(Event {
            seq,
            kind,
            bytes,
            welcome,
        });
        seq
    }

    fn open(&mut self, op: &str, bytes: Vec<u8>, welcome: Vec<u8>) -> Result<u64, Rejected> {
        let invitation = Some(welcome);
        if let Some(seq) = self.previous(op, 1, &bytes, &invitation)? {
            return Ok(seq);
        }
        if self.epoch != 0 {
            return Err(Rejected::Conflict);
        }
        let seq = self.append(op, 1, Kind::Open, bytes, invitation);
        self.epoch = 1;
        Ok(seq)
    }

    fn application(
        &mut self,
        op: &str,
        attempt: u32,
        epoch: u64,
        bytes: Vec<u8>,
    ) -> Result<u64, Rejected> {
        // Accepted retry must be resolved before checking a later epoch.
        if let Some(seq) = self.previous(op, attempt, &bytes, &None)? {
            return Ok(seq);
        }
        if epoch != self.epoch {
            return Err(Rejected::StaleEpoch);
        }
        Ok(self.append(op, attempt, Kind::Application, bytes, None))
    }

    fn commit(
        &mut self,
        who: &'static str,
        op: &str,
        attempt: u32,
        epoch: u64,
        prefix: u64,
        bytes: Vec<u8>,
    ) -> Result<u64, Rejected> {
        if let Some(seq) = self.previous(op, attempt, &bytes, &None)? {
            return Ok(seq);
        }
        if epoch != self.epoch {
            return Err(Rejected::StaleEpoch);
        }
        if prefix != self.head() || self.applied_prefix(who) != self.head() {
            return Err(Rejected::SyncRequired);
        }
        let seq = self.append(op, attempt, Kind::Commit, bytes, None);
        self.epoch += 1;
        Ok(seq)
    }

    fn close(&mut self, op: &str, attempt: u32) -> CloseResult {
        let key = (op.to_owned(), attempt);
        if let Some(Attempt::Accepted { seq, .. }) = self.attempts.get(&key) {
            return CloseResult::AlreadyAccepted(*seq);
        }
        // Includes an old request that has not reached the relay yet.
        self.attempts.insert(key, Attempt::Closed);
        CloseResult::Closed
    }

    fn fetch(&mut self, who: &'static str) -> Vec<Event> {
        let issued = self.issued.entry(who).or_default();
        for event in &self.events {
            issued.insert(event.seq);
        }
        self.events.clone()
    }

    fn ack(&mut self, who: &'static str, seq: u64, protocol_applied: bool) -> Result<(), Rejected> {
        if !self.issued.get(who).is_some_and(|ids| ids.contains(&seq)) {
            return Err(Rejected::NotIssued);
        }
        self.transported.entry(who).or_default().insert(seq);
        if protocol_applied {
            self.applied.entry(who).or_default().insert(seq);
        }
        Ok(())
    }

    fn applied_prefix(&self, who: &'static str) -> u64 {
        let mut prefix = 0;
        while self
            .applied
            .get(who)
            .is_some_and(|ids| ids.contains(&(prefix + 1)))
        {
            prefix += 1;
        }
        prefix
    }

    fn ack_local_prefix(&mut self, who: &'static str, host: &HostDb) {
        self.fetch(who);
        for seq in 1..=host.prefix() {
            self.ack(who, seq, true).unwrap();
        }
    }
}

fn bytes(prepared: &Prepared) -> Vec<u8> {
    prepared.wire.as_ref().unwrap().clone()
}

fn bootstrap_pair() -> (HostDb, HostDb, Relay) {
    let mut a = HostDb::new(b"dummy-alice-device-epoch-1");
    let mut b = HostDb::new(b"dummy-bob-device-epoch-1");
    let package = evaluate(&b.state, Operation::KeyPackage).unwrap();
    let package_bytes = bytes(&package);
    b.commit(package, None, FailAt::Never).unwrap();
    let prepared = evaluate(
        &a.state,
        Operation::Open {
            group_id: b"dummy-two-leaf-group".to_vec(),
            peer_identity: b"dummy-bob-device-epoch-1".to_vec(),
            key_package: package_bytes,
        },
    )
    .unwrap();
    let commit = bytes(&prepared);
    let welcome = prepared.welcome.as_ref().unwrap().clone();
    a.commit(prepared, None, FailAt::Never).unwrap();
    let mut relay = Relay::default();
    let seq = relay
        .open("open-operation", commit.clone(), welcome.clone())
        .unwrap();
    // Lose the first response. Re-send exact prepared bytes, not another Add.
    assert_eq!(relay.open("open-operation", commit, welcome), Ok(seq));
    assert_eq!(relay.events.len(), 1);
    a.apply(Operation::MergeAcceptedCommit, Some(seq));
    let delivered = relay.fetch("bob");
    let initial = &delivered[0];
    assert_eq!(initial.kind, Kind::Open);
    b.apply(
        Operation::Join {
            group_id: b"dummy-two-leaf-group".to_vec(),
            peer_identity: b"dummy-alice-device-epoch-1".to_vec(),
            welcome: initial.welcome.as_ref().unwrap().clone(),
        },
        Some(seq),
    );
    relay.ack_local_prefix("alice", &a);
    relay.ack_local_prefix("bob", &b);
    assert_eq!(a.state.epoch().unwrap(), 1);
    assert!(a.state.epoch_authenticator().unwrap() == b.state.epoch_authenticator().unwrap());
    (a, b, relay)
}

fn receive(host: &mut HostDb, relay: &mut Relay, who: &'static str, seq: u64) {
    let event = relay.fetch(who).into_iter().find(|e| e.seq == seq).unwrap();
    host.apply(Operation::Receive(event.bytes), Some(seq));
    relay.ack_local_prefix(who, host);
}

#[test]
fn two_stage_open_bidirectional_application_and_snapshot_reload() {
    let (mut a, mut b, mut relay) = bootstrap_pair();
    // First application is a distinct relay transaction after the open/merge.
    let prepared = evaluate(&a.state, Operation::Send(b"dummy-a-to-b".to_vec())).unwrap();
    let ciphertext = bytes(&prepared);
    a.commit(prepared, None, FailAt::Never).unwrap();
    let seq = relay
        .application("a-message", 1, 1, ciphertext.clone())
        .unwrap();
    a.own_echo(seq, &ciphertext);
    relay.ack_local_prefix("alice", &a);
    receive(&mut b, &mut relay, "bob", seq);
    assert!(b.history.last().unwrap() == b"dummy-a-to-b");
    let prepared = evaluate(&b.state, Operation::Send(b"dummy-b-to-a".to_vec())).unwrap();
    let ciphertext = bytes(&prepared);
    b.commit(prepared, None, FailAt::Never).unwrap();
    let seq = relay
        .application("b-message", 1, 1, ciphertext.clone())
        .unwrap();
    b.own_echo(seq, &ciphertext);
    receive(&mut a, &mut relay, "alice", seq);
    assert!(a.history.last().unwrap() == b"dummy-b-to-a");
    assert_eq!(a.history.len(), 1);
    assert_eq!(b.history.len(), 1);
    assert_eq!(relay.events.len(), 3);
}

#[test]
fn copy_on_write_host_failure_keeps_state_history_and_outbox_atomic() {
    let (mut a, mut b, mut relay) = bootstrap_pair();
    let before = a.state.encode_secret().unwrap();
    let outbox_count = a.outbox.len();
    for fail in [FailAt::AfterProviderPatch, FailAt::BeforeCommit] {
        let prepared =
            evaluate(&a.state, Operation::Send(b"dummy-not-dispatched".to_vec())).unwrap();
        assert_eq!(
            a.commit(prepared, None, fail),
            Err(Error::InjectedCommitFailure)
        );
        assert!(a.state.encode_secret().unwrap() == before);
        assert_eq!(a.outbox.len(), outbox_count);
        assert!(a.history.is_empty());
        assert_eq!(relay.head(), 1);
    }
    let prepared = evaluate(&a.state, Operation::Send(b"dummy-atomic-inbox".to_vec())).unwrap();
    let ciphertext = bytes(&prepared);
    a.commit(prepared, None, FailAt::Never).unwrap();
    let seq = relay
        .application("atomic-message", 1, 1, ciphertext.clone())
        .unwrap();
    relay.fetch("bob");
    let before = b.state.encode_secret().unwrap();
    let prepared = evaluate(&b.state, Operation::Receive(ciphertext.clone())).unwrap();
    assert_eq!(
        b.commit(prepared, Some(seq), FailAt::BeforeCommit),
        Err(Error::InjectedCommitFailure)
    );
    assert!(b.state.encode_secret().unwrap() == before);
    assert!(b.history.is_empty());
    assert_eq!(b.prefix(), 1);
    assert_eq!(relay.applied_prefix("bob"), 1);
    receive(&mut b, &mut relay, "bob", seq);
    assert!(b.history.last().unwrap() == b"dummy-atomic-inbox");
    assert_eq!(b.history.len(), 1);
}

#[test]
fn stale_prepared_revision_cannot_overwrite_a_committed_snapshot() {
    let (mut a, _, _) = bootstrap_pair();
    let stale = evaluate(&a.state, Operation::Send(b"dummy-stale".to_vec())).unwrap();
    let current = evaluate(&a.state, Operation::Send(b"dummy-current".to_vec())).unwrap();
    a.commit(current, None, FailAt::Never).unwrap();
    let encoded = a.state.encode_secret().unwrap();
    let count = a.outbox.len();
    assert_eq!(
        a.commit(stale, None, FailAt::Never),
        Err(Error::RevisionConflict)
    );
    assert!(a.state.encode_secret().unwrap() == encoded);
    assert_eq!(a.outbox.len(), count);
}

#[test]
fn commit_barrier_requires_protocol_applied_not_transport_or_hole_ack() {
    let (mut a, mut b, mut relay) = bootstrap_pair();
    let p = evaluate(&b.state, Operation::Send(b"dummy-old-epoch".to_vec())).unwrap();
    let app = bytes(&p);
    b.commit(p, None, FailAt::Never).unwrap();
    let app_seq = relay.application("b-old", 1, 1, app.clone()).unwrap();
    b.own_echo(app_seq, &app);
    let p = evaluate(&a.state, Operation::Update).unwrap();
    let rejected_commit = bytes(&p);
    a.commit(p, None, FailAt::Never).unwrap();
    assert_eq!(
        relay.ack("not-issued-device", app_seq, true),
        Err(Rejected::NotIssued)
    );
    relay.fetch("alice");
    relay.ack("alice", app_seq, false).unwrap();
    assert_eq!(
        relay.commit("alice", "a-update", 1, 1, app_seq, rejected_commit.clone()),
        Err(Rejected::SyncRequired)
    );
    assert_eq!(relay.head(), 2);
    assert_eq!(relay.close("a-update", 1), CloseResult::Closed);
    a.apply(Operation::ClearClosedCommit, None);
    receive(&mut a, &mut relay, "alice", app_seq);
    assert!(a.history.last().unwrap() == b"dummy-old-epoch");
    let p = evaluate(&a.state, Operation::Update).unwrap();
    let fresh = bytes(&p);
    a.commit(p, None, FailAt::Never).unwrap();
    let commit_seq = relay
        .commit("alice", "a-update", 2, 1, a.prefix(), fresh)
        .unwrap();
    assert_eq!(
        relay.commit("alice", "a-update", 1, 1, app_seq, rejected_commit),
        Err(Rejected::Closed)
    );
    a.apply(Operation::MergeAcceptedCommit, Some(commit_seq));
    receive(&mut b, &mut relay, "bob", commit_seq);
    assert_eq!(a.state.epoch().unwrap(), 2);
    assert!(a.state.epoch_authenticator().unwrap() == b.state.epoch_authenticator().unwrap());
    // Explicit out-of-order protocol ACK cannot skip the missing prefix.
    let mut holes = Relay {
        events: relay.events.clone(),
        ..Relay::default()
    };
    holes.fetch("dummy");
    holes.ack("dummy", 3, true).unwrap();
    assert_eq!(holes.applied_prefix("dummy"), 0);
}

#[test]
fn competing_commits_ack_loss_and_closed_delayed_candidate() {
    let (mut a, mut b, mut relay) = bootstrap_pair();
    let pa = evaluate(&a.state, Operation::Update).unwrap();
    let ca = bytes(&pa);
    a.commit(pa, None, FailAt::Never).unwrap();
    let pb = evaluate(&b.state, Operation::Update).unwrap();
    let cb = bytes(&pb);
    b.commit(pb, None, FailAt::Never).unwrap();
    let winner = relay
        .commit("bob", "b-update", 1, 1, 1, cb.clone())
        .unwrap();
    // Accepted response is lost; a new epoch must not turn retry into rejection.
    assert_eq!(relay.commit("bob", "b-update", 1, 1, 1, cb), Ok(winner));
    assert_eq!(
        relay.commit("alice", "a-update", 1, 1, 1, ca.clone()),
        Err(Rejected::StaleEpoch)
    );
    assert_eq!(relay.close("a-update", 1), CloseResult::Closed);
    a.apply(Operation::ClearClosedCommit, None);
    b.apply(Operation::MergeAcceptedCommit, Some(winner));
    receive(&mut a, &mut relay, "alice", winner);
    assert_eq!(
        relay.commit("alice", "a-update", 1, 1, 1, ca),
        Err(Rejected::Closed)
    );
    assert_eq!(
        relay
            .events
            .iter()
            .filter(|e| e.kind == Kind::Commit)
            .count(),
        1
    );
    assert!(a.state.epoch_authenticator().unwrap() == b.state.epoch_authenticator().unwrap());
    let next = evaluate(&a.state, Operation::Update).unwrap();
    let next_bytes = bytes(&next);
    a.commit(next, None, FailAt::Never).unwrap();
    let next_seq = relay
        .commit("alice", "a-update", 2, 2, 2, next_bytes)
        .unwrap();
    a.apply(Operation::MergeAcceptedCommit, Some(next_seq));
    receive(&mut b, &mut relay, "bob", next_seq);
    assert_eq!(a.state.epoch().unwrap(), 3);
    assert!(a.state.epoch_authenticator().unwrap() == b.state.epoch_authenticator().unwrap());
}

#[test]
fn old_epoch_delayed_application_closed_before_reencrypt_is_one_logical_message() {
    let (mut a, mut b, mut relay) = bootstrap_pair();
    let p = evaluate(
        &a.state,
        Operation::Send(b"dummy-reencrypted-once".to_vec()),
    )
    .unwrap();
    let old = bytes(&p);
    a.commit(p, None, FailAt::Never).unwrap();
    let p = evaluate(&b.state, Operation::Update).unwrap();
    let commit = bytes(&p);
    b.commit(p, None, FailAt::Never).unwrap();
    let seq = relay.commit("bob", "b-update", 1, 1, 1, commit).unwrap();
    b.apply(Operation::MergeAcceptedCommit, Some(seq));
    assert_eq!(
        relay.application("logical-a", 1, 1, old.clone()),
        Err(Rejected::StaleEpoch)
    );
    assert_eq!(relay.close("logical-a", 1), CloseResult::Closed);
    receive(&mut a, &mut relay, "alice", seq);
    let p = evaluate(
        &a.state,
        Operation::Send(b"dummy-reencrypted-once".to_vec()),
    )
    .unwrap();
    let new = bytes(&p);
    a.commit(p, None, FailAt::Never).unwrap();
    let seq = relay.application("logical-a", 2, 2, new.clone()).unwrap();
    assert_eq!(
        relay.application("logical-a", 1, 1, old),
        Err(Rejected::Closed)
    );
    assert_eq!(relay.application("logical-a", 2, 2, new), Ok(seq));
    receive(&mut b, &mut relay, "bob", seq);
    assert_eq!(b.history.len(), 1);
    assert!(b.history[0] == b"dummy-reencrypted-once");
    assert_eq!(
        relay
            .events
            .iter()
            .filter(|e| e.kind == Kind::Application)
            .count(),
        1
    );
}

#[test]
fn accepted_old_epoch_retry_wins_over_close_after_commit_advances_epoch() {
    let (mut a, mut b, mut relay) = bootstrap_pair();
    let p = evaluate(
        &a.state,
        Operation::Send(b"dummy-accepted-before-update".to_vec()),
    )
    .unwrap();
    let app = bytes(&p);
    a.commit(p, None, FailAt::Never).unwrap();
    let seq = relay.application("logical-a", 1, 1, app.clone()).unwrap();
    a.own_echo(seq, &app);
    receive(&mut b, &mut relay, "bob", seq);
    let p = evaluate(&b.state, Operation::Update).unwrap();
    let commit = bytes(&p);
    b.commit(p, None, FailAt::Never).unwrap();
    let commit_seq = relay
        .commit("bob", "b-update", 1, 1, b.prefix(), commit)
        .unwrap();
    b.apply(Operation::MergeAcceptedCommit, Some(commit_seq));
    receive(&mut a, &mut relay, "alice", commit_seq);
    let count = relay.events.len();
    assert_eq!(relay.application("logical-a", 1, 1, app), Ok(seq));
    assert_eq!(
        relay.close("logical-a", 1),
        CloseResult::AlreadyAccepted(seq)
    );
    assert_eq!(
        relay.application("logical-a", 2, 2, vec![0]),
        Err(Rejected::Conflict)
    );
    assert_eq!(relay.events.len(), count);
    assert_eq!(b.history.len(), 1);
}

#[test]
fn malformed_real_ciphertext_does_not_mutate_durable_host() {
    let (mut a, b, _) = bootstrap_pair();
    // A plaintext body cannot consume the entire wire budget: MLS adds overhead.
    let sender_before = a.state.encode_secret().unwrap();
    assert!(evaluate(&a.state, Operation::Send(vec![0; 65_537])).is_err());
    assert!(a.state.encode_secret().unwrap() == sender_before);
    let p = evaluate(&a.state, Operation::Send(b"dummy-truncated".to_vec())).unwrap();
    let mut damaged = bytes(&p);
    a.commit(p, None, FailAt::Never).unwrap();
    damaged.truncate(damaged.len() / 2);
    let before = b.state.encode_secret().unwrap();
    assert!(evaluate(&b.state, Operation::Receive(damaged)).is_err());
    assert!(b.state.encode_secret().unwrap() == before);
    assert!(b.history.is_empty());
}

#[test]
fn authentication_failure_preserves_ratchet_for_the_original_ciphertext() {
    let (mut a, mut b, mut relay) = bootstrap_pair();
    let prepared = evaluate(
        &a.state,
        Operation::Send(b"dummy-authentication-retry".to_vec()),
    )
    .unwrap();
    let ciphertext = bytes(&prepared);
    a.commit(prepared, None, FailAt::Never).unwrap();
    let mut altered = ciphertext.clone();
    let last = altered.len() - 1;
    altered[last] ^= 1;
    let before = b.state.encode_secret().unwrap();
    assert!(evaluate(&b.state, Operation::Receive(altered)).is_err());
    assert!(b.state.encode_secret().unwrap() == before);
    let seq = relay
        .application("authenticated-original", 1, 1, ciphertext)
        .unwrap();
    receive(&mut b, &mut relay, "bob", seq);
    assert!(b.history.last().unwrap() == b"dummy-authentication-retry");
}

/*
 * chrono-protocol
 * sealed_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/08.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Envelope keys and HPKE envelopes (sender hiding S2). Fresh dummy states only;
//! keys, payloads and envelopes are never printed.
use super::sealed::*;
use super::*;

fn identity(account: u8) -> Vec<u8> {
    CredentialBinding {
        environment: 1,
        account: [account; 16],
        device: [account + 20; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}

const MAILBOX: [u8; 16] = [7; 16];

fn seal(publication: &SealedKeyPublication, mailbox: &[u8], payload: &[u8]) -> Result<Vec<u8>> {
    seal_envelope(&SealRequest {
        sealed_public_key: publication.public_key.clone(),
        key_version: publication.version,
        mailbox_id: mailbox.to_vec(),
        payload: payload.to_vec(),
    })
}

fn open(state: &Snapshot, mailbox: &[u8], envelope: &[u8]) -> Result<Vec<u8>> {
    state
        .open_envelope(&OpenRequest {
            mailbox_id: mailbox.to_vec(),
            envelope: envelope.to_vec(),
        })
        .map(|v| v.to_vec())
}

fn verification(state: &Snapshot, publication: &SealedKeyPublication) -> SealedKeyVerification {
    let (credential, public) = state.public_identity();
    SealedKeyVerification {
        credential: credential.to_vec(),
        public_key: public.to_vec(),
        key_version: publication.version,
        mailbox_id: MAILBOX.to_vec(),
        access_key: publication.access_key.clone(),
        sealed_public_key: publication.public_key.clone(),
        signature: publication.signature.clone(),
    }
}

#[test]
fn a_rotated_key_is_signed_and_an_envelope_round_trips_through_both_codecs() {
    let bob = Snapshot::bootstrap(&identity(2)).unwrap();
    assert!(bob.sealed_key_versions().unwrap().is_empty());
    let (bob, key) = bob.rotate_sealed_key(&MAILBOX).unwrap();
    assert!(
        key.version == 1
            && key.public_key.len() == SEALED_PUBLIC_KEY_SIZE
            && key.signature.len() == 64
    );
    assert!(
        key.access_key.len() == SEALED_ACCESS_KEY_SIZE && key.access_key.iter().any(|b| *b != 0)
    );
    assert!(bob.revision == 1 && bob.sealed_key_versions().unwrap() == vec![1]);
    verify_sealed_key(&verification(&bob, &key)).unwrap();
    // S3f: the access key is returned for registration and never kept in the state.
    for bytes in [
        bob.encode_secret().unwrap(),
        bob.encode_compact_secret().unwrap(),
    ] {
        assert!(!bytes
            .windows(key.access_key.len())
            .any(|w| w == key.access_key.as_slice()));
    }
    assert!(!format!("{key:?}").contains(&format!("{:?}", key.access_key)));

    let payload = b"mls private message bytes".to_vec();
    let envelope = seal(&key, &MAILBOX, &payload).unwrap();
    assert!(envelope.len() == 15 + SEALED_ENC_SIZE + payload.len() + 16);
    assert!(&envelope[..4] == b"STSE" && envelope[4] == 1 && envelope[5..7] == [0x64, 0x7a]);
    assert!(open(&bob, &MAILBOX, &envelope).unwrap() == payload);
    // Two seals of the same payload differ (fresh encapsulation).
    assert!(seal(&key, &MAILBOX, &payload).unwrap() != envelope);
    // The key survives both state codecs.
    for bytes in [
        bob.encode_secret().unwrap(),
        bob.encode_compact_secret().unwrap(),
    ] {
        let restored = Snapshot::decode_secret(&bytes).unwrap();
        assert!(open(&restored, &MAILBOX, &envelope).unwrap() == payload);
    }
}

#[test]
fn states_without_an_envelope_key_keep_their_exact_bytes() {
    let bob = Snapshot::bootstrap(&identity(2)).unwrap();
    let json = bob.encode_secret().unwrap();
    let compact = bob.encode_compact_secret().unwrap();
    let restored = Snapshot::decode_secret(&json).unwrap();
    assert!(
        restored.encode_secret().unwrap() == json
            && restored.encode_compact_secret().unwrap() == compact
    );
    assert!(!String::from_utf8_lossy(&json).contains("SafeTapSealedKey"));
}

#[test]
fn misaddressed_tampered_or_foreign_envelopes_do_not_open() {
    let (bob, key) = Snapshot::bootstrap(&identity(2))
        .unwrap()
        .rotate_sealed_key(&MAILBOX)
        .unwrap();
    let (carol, _) = Snapshot::bootstrap(&identity(3))
        .unwrap()
        .rotate_sealed_key(&MAILBOX)
        .unwrap();
    let envelope = seal(&key, &MAILBOX, b"payload").unwrap();
    let crypto = |result: Result<Vec<u8>>| matches!(result, Err(Error::CryptoRejected));
    // Another mailbox (bound through HPKE info) and another recipient's key.
    assert!(crypto(open(&bob, &[8; 16], &envelope)));
    assert!(crypto(open(&carol, &MAILBOX, &envelope)));
    // Every byte of the header and body is authenticated.
    for index in [
        0,
        4,
        6,
        15,
        15 + SEALED_ENC_SIZE - 1,
        15 + SEALED_ENC_SIZE,
        envelope.len() - 1,
    ] {
        let mut changed = envelope.clone();
        changed[index] ^= 1;
        assert!(open(&bob, &MAILBOX, &changed).is_err(), "byte {index}");
    }
    // A changed key version names a key Bob does not have.
    let mut other_version = envelope.clone();
    other_version[14] ^= 1;
    assert!(matches!(
        open(&bob, &MAILBOX, &other_version),
        Err(Error::StateUnavailable)
    ));
    // Truncation and extra bytes.
    assert!(crypto(open(
        &bob,
        &MAILBOX,
        &envelope[..envelope.len() - 1]
    )));
    assert!(crypto(open(
        &bob,
        &MAILBOX,
        &[envelope.clone(), vec![0]].concat()
    )));
    assert!(matches!(
        open(&bob, &MAILBOX, &envelope[..20]),
        Err(Error::InvalidInput)
    ));
    // Invalid mailbox ids.
    for mailbox in [vec![0; 16], vec![7; 15], vec![7; 17]] {
        assert!(matches!(
            open(&bob, &mailbox, &envelope),
            Err(Error::InvalidInput)
        ));
        assert!(matches!(
            seal(&key, &mailbox, b"payload"),
            Err(Error::InvalidInput)
        ));
    }
}

#[test]
fn rotation_keeps_the_previous_key_only() {
    let (bob, first) = Snapshot::bootstrap(&identity(2))
        .unwrap()
        .rotate_sealed_key(&MAILBOX)
        .unwrap();
    let old = seal(&first, &MAILBOX, b"sealed to version 1").unwrap();
    let (bob, second) = bob.rotate_sealed_key(&MAILBOX).unwrap();
    assert!(
        second.version == 2
            && second.public_key != first.public_key
            && second.access_key != first.access_key
    );
    assert!(bob.sealed_key_versions().unwrap() == vec![1, 2]);
    assert!(open(&bob, &MAILBOX, &old).unwrap() == b"sealed to version 1");
    let (bob, third) = bob.rotate_sealed_key(&MAILBOX).unwrap();
    assert!(third.version == 3 && bob.sealed_key_versions().unwrap() == vec![2, 3]);
    assert!(matches!(
        open(&bob, &MAILBOX, &old),
        Err(Error::StateUnavailable)
    ));
    assert!(open(&bob, &MAILBOX, &seal(&second, &MAILBOX, b"v2").unwrap()).unwrap() == b"v2");
    assert!(open(&bob, &MAILBOX, &seal(&third, &MAILBOX, b"v3").unwrap()).unwrap() == b"v3");
}

#[test]
fn a_published_key_verifies_only_for_its_own_identity_version_and_bytes() {
    let (bob, key) = Snapshot::bootstrap(&identity(2))
        .unwrap()
        .rotate_sealed_key(&MAILBOX)
        .unwrap();
    let carol = Snapshot::bootstrap(&identity(3)).unwrap();
    let base = || verification(&bob, &key);
    let with = |change: &dyn Fn(&mut SealedKeyVerification)| {
        let mut request = base();
        change(&mut request);
        request
    };
    let rejected = |request: SealedKeyVerification| {
        matches!(verify_sealed_key(&request), Err(Error::CryptoRejected))
    };
    assert!(rejected(with(&|r: &mut SealedKeyVerification| r
        .credential =
        identity(3))));
    assert!(rejected(with(&|r: &mut SealedKeyVerification| r
        .public_key =
        carol.public_identity().1.to_vec())));
    assert!(rejected(with(&|r: &mut SealedKeyVerification| r
        .key_version =
        2)));
    // S3f: the mailbox and the access key are signed with the envelope key.
    assert!(rejected(with(&|r: &mut SealedKeyVerification| r
        .mailbox_id =
        vec![8; 16])));
    let mut access = base();
    access.access_key[31] ^= 1;
    assert!(rejected(access));
    assert!(rejected(with(&|r: &mut SealedKeyVerification| r
        .access_key =
        bob.rotate_sealed_key(&MAILBOX)
            .unwrap()
            .1
            .access_key
            .clone())));
    let mut flipped = base();
    flipped.sealed_public_key[0] ^= 1;
    assert!(rejected(flipped));
    let mut signature = base();
    signature.signature[0] ^= 1;
    assert!(rejected(signature));
    let invalid = |request: SealedKeyVerification| {
        matches!(verify_sealed_key(&request), Err(Error::InvalidInput))
    };
    assert!(invalid(with(&|r: &mut SealedKeyVerification| r
        .key_version =
        0)));
    assert!(invalid(with(&|r: &mut SealedKeyVerification| r
        .sealed_public_key =
        vec![1; 32])));
    assert!(invalid(with(&|r: &mut SealedKeyVerification| r
        .signature =
        vec![1; 63])));
    assert!(invalid(with(&|r: &mut SealedKeyVerification| r
        .credential =
        vec![1; 49])));
    assert!(invalid(with(&|r: &mut SealedKeyVerification| r
        .mailbox_id =
        vec![0; 16])));
    assert!(invalid(with(&|r: &mut SealedKeyVerification| r
        .mailbox_id =
        vec![7; 15])));
    assert!(invalid(with(&|r: &mut SealedKeyVerification| r
        .access_key =
        vec![0; 32])));
    assert!(invalid(with(&|r: &mut SealedKeyVerification| r
        .access_key =
        vec![1; 31])));
    // A signature over the v1 content (no mailbox or access key) does not verify.
    let (credential, _) = bob.public_identity();
    let mut v1 = b"SafeTap Sealed Key v1\0".to_vec();
    v1.extend_from_slice(credential);
    v1.extend_from_slice(&key.version.to_be_bytes());
    v1.extend_from_slice(&key.public_key);
    let old = with(&|r: &mut SealedKeyVerification| r.signature = bob.sign_validated(&v1).unwrap());
    assert!(rejected(old));
    // Rotation needs a valid mailbox and leaves the state untouched otherwise.
    for mailbox in [vec![0; 16], vec![7; 15], vec![7; 17]] {
        assert!(matches!(
            bob.rotate_sealed_key(&mailbox),
            Err(Error::InvalidInput)
        ));
    }
}

#[test]
fn seal_rejects_bad_inputs_and_the_size_bound_is_exact() {
    let (bob, key) = Snapshot::bootstrap(&identity(2))
        .unwrap()
        .rotate_sealed_key(&MAILBOX)
        .unwrap();
    let largest = MAX_ENVELOPE - 15 - SEALED_ENC_SIZE - 16;
    let envelope = seal(&key, &MAILBOX, &vec![5; largest]).unwrap();
    assert!(
        envelope.len() == MAX_ENVELOPE && open(&bob, &MAILBOX, &envelope).unwrap().len() == largest
    );
    assert!(matches!(
        seal(&key, &MAILBOX, &vec![5; largest + 1]),
        Err(Error::InvalidInput)
    ));
    assert!(matches!(
        seal(&key, &MAILBOX, &[]),
        Err(Error::InvalidInput)
    ));
    let zero = SealRequest {
        sealed_public_key: key.public_key.clone(),
        key_version: 0,
        mailbox_id: MAILBOX.to_vec(),
        payload: vec![1],
    };
    assert!(matches!(seal_envelope(&zero), Err(Error::InvalidInput)));
    let short = SealRequest {
        sealed_public_key: vec![1; 32],
        key_version: 1,
        mailbox_id: MAILBOX.to_vec(),
        payload: vec![1],
    };
    assert!(matches!(seal_envelope(&short), Err(Error::InvalidInput)));
}

#[test]
fn a_stored_key_of_an_unexpected_shape_fails_closed() {
    let (mut bob, key) = Snapshot::bootstrap(&identity(2))
        .unwrap()
        .rotate_sealed_key(&MAILBOX)
        .unwrap();
    let envelope = seal(&key, &MAILBOX, b"payload").unwrap();
    let mut values = bob.kv.clone();
    let mut odd = b"SafeTapSealedKey".to_vec();
    odd.push(1);
    values.insert(odd, vec![1, 2, 3].into());
    bob.kv = values;
    assert!(matches!(
        bob.sealed_key_versions(),
        Err(Error::StateUnavailable)
    ));
    assert!(matches!(
        bob.rotate_sealed_key(&MAILBOX),
        Err(Error::StateUnavailable)
    ));
    // Opening reads only the named version and still works.
    assert!(open(&bob, &MAILBOX, &envelope).unwrap() == b"payload");
}

/// The envelope's HPKE suite id carries KEM 0x647a: an independent hpke-rs
/// receiver configured for X-Wing 0x647a opens it, and one configured for the
/// obsolete 0x004D does not.
#[test]
fn an_independent_hpke_receiver_opens_the_envelope_only_as_kem_0x647a() {
    use hpke_rs::{
        hpke_types::{AeadAlgorithm, KdfAlgorithm, KemAlgorithm},
        Hpke, HpkePrivateKey, Mode,
    };
    use hpke_rs_rust_crypto::HpkeRustCrypto;
    let (bob, key) = Snapshot::bootstrap(&identity(2))
        .unwrap()
        .rotate_sealed_key(&MAILBOX)
        .unwrap();
    let envelope = seal(&key, &MAILBOX, b"cross-checked payload").unwrap();
    let stored = bob
        .kv
        .get(
            [b"SafeTapSealedKey".as_slice(), &1u64.to_be_bytes()]
                .concat()
                .as_slice(),
        )
        .unwrap();
    let length = u16::from_be_bytes([stored[0], stored[1]]) as usize;
    let private = HpkePrivateKey::new(stored[2..2 + length].to_vec());
    let info = [ENVELOPE_INFO, MAILBOX.as_slice()].concat();
    let (head, rest) = envelope.split_at(15);
    let (enc, ciphertext) = rest.split_at(SEALED_ENC_SIZE);
    let receiver = |kem| {
        Hpke::<HpkeRustCrypto>::new(
            Mode::Base,
            kem,
            KdfAlgorithm::HkdfSha256,
            AeadAlgorithm::Aes128Gcm,
        )
    };
    let opened = receiver(KemAlgorithm::XWingDraft06)
        .open(enc, &private, &info, head, ciphertext, None, None, None)
        .unwrap();
    assert!(
        opened == b"cross-checked payload" && KemAlgorithm::XWingDraft06 as u16 == ENVELOPE_KEM
    );
    #[allow(deprecated)]
    let obsolete = receiver(KemAlgorithm::XWingDraft06Obsolete);
    assert!(obsolete
        .open(enc, &private, &info, head, ciphertext, None, None, None)
        .is_err());
}

// Past epochs: an envelope may arrive after a newer Commit.
use super::selected_group_tests::{pair, route};

fn send(state: &Snapshot, body: &[u8]) -> (Snapshot, RoutingBinding, Vec<u8>) {
    let sent = evaluate_in_group(
        state,
        &[55; 16],
        Operation::SendBound {
            binding: route(55),
            body: body.to_vec(),
        },
    )
    .unwrap();
    (
        sent.prepared.next,
        sent.effective_binding.unwrap(),
        sent.prepared.wire.unwrap(),
    )
}

fn receive(state: &Snapshot, binding: &RoutingBinding, wire: &[u8]) -> Result<Vec<u8>> {
    evaluate_in_group(
        state,
        &[55; 16],
        Operation::ReceiveBound {
            binding: binding.clone(),
            wire: wire.to_vec(),
        },
    )
    .map(|r| r.prepared.plaintext.unwrap())
}

/// Alice commits an update; Bob applies it; Alice merges. Both advance one epoch.
fn advance(alice: &Snapshot, bob: &Snapshot) -> (Snapshot, Snapshot) {
    let update = evaluate_in_group(alice, &[55; 16], Operation::Update).unwrap();
    let wire = update.prepared.wire.clone().unwrap();
    let bob = evaluate_in_group(bob, &[55; 16], Operation::ReceiveControl(wire))
        .unwrap()
        .prepared
        .next;
    let alice = evaluate_in_group(
        &update.prepared.next,
        &[55; 16],
        Operation::MergeAcceptedCommit,
    )
    .unwrap()
    .prepared
    .next;
    (alice, bob)
}

fn policy(state: &Snapshot) -> openmls::group::PastEpochDeletionPolicy {
    let provider = state.provider().unwrap();
    MlsGroup::load(provider.storage(), &GroupId::from_slice(&[55; 16]))
        .unwrap()
        .unwrap()
        .past_epoch_deletion_policy()
        .clone()
}

/// Runs this thread's past-epoch clock ahead until dropped.
struct ClockAhead;
impl ClockAhead {
    fn by(duration: std::time::Duration) -> Self {
        crate::CLOCK_AHEAD.with(|c| c.set(duration));
        ClockAhead
    }
}
impl Drop for ClockAhead {
    fn drop(&mut self) {
        crate::CLOCK_AHEAD.with(|c| c.set(std::time::Duration::ZERO));
    }
}
const DAY: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

#[test]
fn c1_a_past_epoch_message_still_decrypts_within_seven_days_without_a_new_commit() {
    let (alice, bob) = pair();
    let (alice, old, wire) = send(&alice, b"late but within the lifetime");
    let (_alice, bob) = advance(&alice, &bob);
    let _clock = ClockAhead::by(6 * DAY);
    assert!(receive(&bob, &old, &wire).unwrap() == b"late but within the lifetime");
}

#[test]
fn c2_past_epoch_secrets_expire_after_seven_days_without_a_new_commit_and_the_deletion_is_stored() {
    let (alice, bob) = pair();
    let (alice, old, wire) = send(&alice, b"too late");
    let (alice, bob) = advance(&alice, &bob);
    {
        let _clock = ClockAhead::by(7 * DAY + std::time::Duration::from_secs(3600));
        // The receive itself enforces the lifetime before decrypting.
        assert!(matches!(
            receive(&bob, &old, &wire),
            Err(Error::CryptoRejected)
        ));
        // C3: the current epoch is never dropped. The receive writes Bob's state, which must store the deletion.
        let (_, now, current) = send(&alice, b"current epoch");
        let received = evaluate_in_group(
            &bob,
            &[55; 16],
            Operation::ReceiveBound {
                binding: now,
                wire: current,
            },
        )
        .unwrap();
        assert!(received.prepared.plaintext.as_deref() == Some(b"current epoch".as_slice()));
        let bob_after = received.prepared.next;
        drop(_clock);
        assert!(
            matches!(receive(&bob_after, &old, &wire), Err(Error::CryptoRejected)),
            "deleted, not only hidden by the clock"
        );
    }
    // Without the clock change the old state still holds epoch 1 (the deletion above came from the lifetime).
    assert!(receive(&bob, &old, &wire).unwrap() == b"too late");
}

#[test]
fn c5_an_old_epoch_that_just_became_past_still_decrypts_a_late_message_and_c6_not_seven_days_later()
{
    let (alice, bob) = pair();
    let (alice, old, wire) = send(&alice, b"epoch began long ago");
    // Epoch 1 began now; eight days later a Commit makes it past.
    let _later = ClockAhead::by(8 * DAY);
    let (_alice, bob) = advance(&alice, &bob);
    assert!(
        receive(&bob, &old, &wire).unwrap() == b"epoch began long ago",
        "became past just now"
    );
    drop(_later);
    let _week_after = ClockAhead::by(8 * DAY + 7 * DAY + std::time::Duration::from_secs(3600));
    assert!(
        matches!(receive(&bob, &old, &wire), Err(Error::CryptoRejected)),
        "seven days after it became past"
    );
}

fn past_epochs_key() -> Vec<u8> {
    [b"SafeTapPastEpochs".as_slice(), &[55u8; 16]].concat()
}

#[test]
fn c7_a_past_epoch_without_a_record_is_dropped_at_the_next_operation() {
    let (alice, bob) = pair();
    let (alice, old, wire) = send(&alice, b"no record");
    let (_alice, mut bob) = advance(&alice, &bob);
    assert!(bob.kv.contains_key(past_epochs_key().as_slice()));
    // A state written by an earlier version has the past epoch but no record of when it became past.
    let mut kv = bob.kv.clone();
    kv.remove(past_epochs_key().as_slice());
    bob.kv = kv;
    assert!(matches!(
        receive(&bob, &old, &wire),
        Err(Error::CryptoRejected)
    ));
}

#[test]
fn c8_a_malformed_record_fails_closed() {
    let (alice, bob) = pair();
    let (alice, _, _) = send(&alice, b"x");
    let (alice, bob) = advance(&alice, &bob);
    let (_, now, current) = send(&alice, b"current");
    for bad in [
        vec![1u8; 15],
        vec![],
        vec![0u8; 64],
        [
            2u64.to_be_bytes(),
            0u64.to_be_bytes(),
            1u64.to_be_bytes(),
            0u64.to_be_bytes(),
        ]
        .concat(),
    ] {
        let mut broken = bob.clone();
        let mut kv = broken.kv.clone();
        kv.insert(past_epochs_key(), bad.into());
        broken.kv = kv;
        assert!(matches!(
            receive(&broken, &now, &current),
            Err(Error::StateUnavailable)
        ));
    }
    assert!(receive(&bob, &now, &current).unwrap() == b"current");
}

#[test]
fn a_message_from_up_to_three_epochs_ago_still_decrypts_but_not_four() {
    let (alice, mut bob) = pair();
    let (alice, first, wire1) = send(&alice, b"sent in epoch 1, arrives after three commits");
    let (mut alice, second, wire2) = send(&alice, b"sent in epoch 1, arrives after four commits");
    assert!(first.mls_epoch == 1 && second.mls_epoch == 1);
    for _ in 0..3 {
        (alice, bob) = advance(&alice, &bob);
    }
    assert!(
        receive(&bob, &first, &wire1).unwrap() == b"sent in epoch 1, arrives after three commits"
    );
    (alice, bob) = advance(&alice, &bob);
    assert!(matches!(
        receive(&bob, &second, &wire2),
        Err(Error::CryptoRejected)
    ));
    // Current-epoch traffic is unaffected.
    let (_, now, wire) = send(&alice, b"current epoch");
    assert!(now.mls_epoch == 5 && receive(&bob, &now, &wire).unwrap() == b"current epoch");
}

#[test]
fn new_groups_keep_three_past_epochs_and_older_groups_are_upgraded_by_the_next_commit() {
    let (alice, bob) = pair();
    let three = openmls::group::PastEpochDeletionPolicy::MaxEpochs(MAX_PAST_EPOCHS);
    assert!(policy(&alice) == three && policy(&bob) == three);
    // A state stored by an earlier version keeps no past epochs.
    let legacy = |state: &Snapshot| {
        let provider = state.provider().unwrap();
        let mut group = MlsGroup::load(provider.storage(), &GroupId::from_slice(&[55; 16]))
            .unwrap()
            .unwrap();
        group
            .set_past_epoch_deletion_policy(
                &provider,
                openmls::group::PastEpochDeletionPolicy::MaxEpochs(0),
            )
            .unwrap();
        let mut next = state.clone();
        next.kv = export(provider).unwrap();
        next
    };
    let (alice, bob) = (legacy(&alice), legacy(&bob));
    assert!(policy(&alice) == openmls::group::PastEpochDeletionPolicy::MaxEpochs(0));
    let (alice, bob) = advance(&alice, &bob);
    assert!(policy(&alice) == three && policy(&bob) == three);
    // From the upgrade on, a message one epoch old decrypts.
    let (alice, old, wire) = send(&alice, b"one epoch old");
    let (_, bob) = advance(&alice, &bob);
    assert!(receive(&bob, &old, &wire).unwrap() == b"one epoch old");
}

// Routing binding: the receiver reads the binding from an opened envelope's MLS message.
fn find(haystack: &[u8], needle: &[u8]) -> usize {
    haystack
        .windows(needle.len())
        .position(|w| w == needle)
        .expect("dummy AAD present")
}

#[test]
fn wire_routing_returns_the_sent_binding_and_receive_bound_authenticates_it() {
    let (alice, bob) = pair();
    let (_, sent, wire) = send(&alice, b"routed");
    let hint = wire_routing(&wire).unwrap();
    assert!(hint == sent);
    assert!(receive(&bob, &hint, &wire).unwrap() == b"routed");
}

#[test]
fn wire_routing_rejects_non_canonical_mismatched_or_foreign_messages() {
    let (alice, bob) = pair();
    let (alice, sent, wire) = send(&alice, b"routed");
    let aad = sent.canonical_bytes().unwrap();
    let at = find(&wire, &aad);
    // Fields 1 and 2 swapped: the same binding, but not its canonical encoding.
    assert!(aad[..4] == [0x08, 0x01, 0x10, 0x01]);
    let mut reordered = wire.clone();
    reordered[at..at + 4].copy_from_slice(&[0x10, 0x01, 0x08, 0x01]);
    assert!(matches!(
        wire_routing(&reordered),
        Err(Error::CryptoRejected)
    ));
    // Outer group id and epoch must match the binding (the outer group id precedes the AAD).
    let outer_group = find(&wire, &[55; 16]);
    assert!(outer_group < at);
    let mut group = wire.clone();
    group[outer_group] ^= 1;
    assert!(matches!(wire_routing(&group), Err(Error::CryptoRejected)));
    let mut epoch = wire.clone();
    epoch[outer_group + 16 + 7] ^= 2;
    assert!(matches!(wire_routing(&epoch), Err(Error::CryptoRejected)));
    // A valid but altered AAD is returned as a hint; MLS then rejects it.
    let logical = at + find(&aad, &[91; 16]);
    let mut altered = wire.clone();
    altered[logical] ^= 1;
    let hint = wire_routing(&altered).unwrap();
    assert!(hint.logical_id != sent.logical_id);
    assert!(matches!(
        receive(&bob, &hint, &altered),
        Err(Error::CryptoRejected)
    ));
    // A Commit (empty AAD) and malformed or oversized input.
    let commit = evaluate_in_group(&alice, &[55; 16], Operation::Update)
        .unwrap()
        .prepared
        .wire
        .unwrap();
    assert!(matches!(wire_routing(&commit), Err(Error::CryptoRejected)));
    // A bare KeyPackage is not an MLS message at all.
    let package = evaluate(
        &Snapshot::bootstrap(&identity(3)).unwrap(),
        Operation::KeyPackage,
    )
    .unwrap()
    .wire
    .unwrap();
    assert!(matches!(wire_routing(&package), Err(Error::InvalidInput)));
    assert!(matches!(
        wire_routing(&wire[..wire.len() - 1]),
        Err(Error::InvalidInput)
    ));
    assert!(matches!(wire_routing(&[]), Err(Error::InvalidInput)));
    assert!(matches!(
        wire_routing(&vec![0; crate::MAX_WIRE + 1]),
        Err(Error::InvalidInput)
    ));
}

// Report tag: the receiver checks the tag against the pinned sender key.
#[test]
fn a_message_with_a_corrupted_report_tag_is_not_received() {
    let (alice, bob) = pair();
    let (_, good_binding, good_wire) = send(&alice, b"tagged");
    assert!(receive(&bob, &good_binding, &good_wire).unwrap() == b"tagged");
    crate::report_tag::CORRUPT_SIGNATURE.with(|flag| flag.set(true));
    let (_, bad_binding, bad_wire) = send(&alice, b"tampered tag");
    crate::report_tag::CORRUPT_SIGNATURE.with(|flag| flag.set(false));
    assert!(matches!(
        receive(&bob, &bad_binding, &bad_wire),
        Err(Error::CryptoRejected)
    ));
}

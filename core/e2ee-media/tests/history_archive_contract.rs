/*
 * chrono-protocol
 * history_archive_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use chrono_protocol_media::{
    archive::{AttachmentManifest, Presence},
    history_archive::{self, Builder, FileReference, HistoryMessage, HistorySink, Kind},
    *,
};
use chrono_protocol_codec::history::{
    Delivery, DraftAttachment, MessageKind, Protection, SenderState,
};
fn message() -> HistoryMessage {
    let mut h = HistoryMessage::default();
    h.version = 1;
    h.thread_id = "thread:123".into();
    h.message_id = "456".into();
    h.sender_state = SenderState::Known as i32;
    h.sender_user_id = Some("7".into());
    h.body = Some("dummy message".into());
    h.message_kind = MessageKind::Text as i32;
    h.protection = Protection::ClientE2ee as i32;
    h.delivery = Delivery::Sent as i32;
    h.e2ee_logical_id = Some(vec![4; 16]);
    h
}
fn reference(h: &HistoryMessage, kind: Kind, reference: Vec<u8>) -> FileReference {
    FileReference {
        thread_id: h.thread_id.clone(),
        message_id: h.message_id.clone(),
        kind,
        reference,
    }
}
fn remote() -> (HistoryMessage, FileReference, Vec<u8>) {
    let mut h = message();
    let mut binding = Binding([0; 65]);
    binding.0[0] = 3;
    binding.0[1..17].fill(2);
    binding.0[17..33].fill(3);
    binding.0[33..49].fill(4);
    binding.0[49..].fill(5);
    let mut cipher = Vec::new();
    seal(
        b"abc".as_slice(),
        &mut cipher,
        &[7; 32],
        &binding,
        Purpose::Media,
        3,
    )
    .unwrap();
    h.media_binding_context = Some(binding.0[..49].to_vec());
    h.attachments = vec![AttachmentManifest {
        blob_id: vec![6; 16],
        representation_id: vec![5; 16],
        content_key: vec![7; 32],
        cipher_sha256: ciphertext_digest(cipher.as_slice()).unwrap().to_vec(),
        plaintext_length: 3,
        file_name: "dummy.bin".into(),
        mime_type: "application/octet-stream".into(),
        width: 0,
        height: 0,
        duration_ms: 0,
        format_version: 1,
        thumbnail: None,
    }];
    let key = reference(&h, Kind::Original, vec![5; 16]);
    (h, key, cipher)
}
#[derive(Default)]
struct Sink {
    messages: usize,
    bytes: Vec<u8>,
    files: usize,
    missing: usize,
}
impl HistorySink for Sink {
    fn message(&mut self, _: &HistoryMessage) -> Result<()> {
        self.messages += 1;
        Ok(())
    }
    fn file_begin(&mut self, _: &FileReference, p: Presence, _: u64) -> Result<()> {
        self.files += 1;
        if p != Presence::Included {
            self.missing += 1;
        }
        Ok(())
    }
    fn file_chunk(&mut self, bytes: &[u8]) -> Result<()> {
        assert!(bytes.len() <= 8192);
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }
    fn file_end(&mut self) -> Result<()> {
        Ok(())
    }
}
#[test]
fn remote_same_ciphertext_is_preserved_verified_and_reusable_offline() {
    let (h, key, cipher) = remote();
    let mut b = Builder::new(Vec::new(), 1, 1).unwrap();
    b.message(&h).unwrap();
    b.file(&key, Presence::Included, &mut cipher.as_slice())
        .unwrap();
    let archive = b.finish().unwrap();
    assert_eq!(&archive[..8], b"STHIST04");
    let mut sink = Sink::default();
    let counts = history_archive::parse_into(archive.as_slice(), &mut sink, "7").unwrap();
    assert_eq!(sink.bytes, cipher);
    assert_eq!(
        (
            counts.messages,
            counts.files,
            counts.included,
            counts.ciphertext_bytes
        ),
        (1, 1, 1, cipher.len() as u64)
    );
}
#[test]
fn wrong_remote_digest_key_binding_or_final_reject_before_finish() {
    for which in 0..4 {
        let (mut h, key, mut cipher) = remote();
        match which {
            0 => h.attachments[0].cipher_sha256[0] ^= 1,
            1 => h.attachments[0].content_key[0] ^= 1,
            2 => h.media_binding_context.as_mut().unwrap()[1] ^= 1,
            _ => {
                let n = cipher.len();
                cipher[n - 1] ^= 1;
                h.attachments[0].cipher_sha256 =
                    ciphertext_digest(cipher.as_slice()).unwrap().to_vec();
            }
        }
        let mut b = Builder::new(Vec::new(), 1, 1).unwrap();
        b.message(&h).unwrap();
        assert!(b
            .file(&key, Presence::Included, &mut cipher.as_slice())
            .is_err());
        assert!(b.finish().is_err());
    }
}
#[test]
fn parser_independently_rejects_corrupt_ciphertext_even_with_structurally_valid_history() {
    let (h, key, cipher) = remote();
    let mut b = Builder::new(Vec::new(), 1, 1).unwrap();
    b.message(&h).unwrap();
    b.file(&key, Presence::Included, &mut cipher.as_slice())
        .unwrap();
    let mut archive = b.finish().unwrap();
    let n = archive.len();
    archive[n - 1] ^= 1;
    assert!(history_archive::parse_into(archive.as_slice(), &mut Sink::default(), "7").is_err());
}
#[test]
fn included_draft_is_local_private_bytes_without_fake_server_key() {
    let mut h = message();
    h.delivery = Delivery::DraftPending as i32;
    h.e2ee_logical_id = None;
    h.draft_attachments = vec![DraftAttachment {
        local_attachment_id: "draft-legacy-UUID".into(),
        file_name: "draft.txt".into(),
        mime_type: "text/plain".into(),
        plaintext_length: 3,
        width: 0,
        height: 0,
    }];
    let key = reference(&h, Kind::Draft, b"draft-legacy-UUID".to_vec());
    let mut b = Builder::new(Vec::new(), 1, 1).unwrap();
    b.message(&h).unwrap();
    b.file(&key, Presence::Included, &mut b"abc".as_slice())
        .unwrap();
    let archive = b.finish().unwrap();
    let mut sink = Sink::default();
    let counts = history_archive::parse_into(archive.as_slice(), &mut sink, "7").unwrap();
    assert_eq!((counts.draft_bytes, counts.ciphertext_bytes), (3, 0));
    assert_eq!(sink.bytes, b"abc");
    assert!(
        history_archive::parse_into(archive.as_slice(), &mut Sink::default(), "other").is_err()
    );
}
#[test]
fn explicit_missing_original_remains_missing() {
    let (h, key, _) = remote();
    let mut b = Builder::new(Vec::new(), 1, 1).unwrap();
    b.message(&h).unwrap();
    b.file(&key, Presence::Expired, &mut std::io::empty())
        .unwrap();
    let archive = b.finish().unwrap();
    let counts =
        history_archive::parse_into(archive.as_slice(), &mut Sink::default(), "7").unwrap();
    assert_eq!((counts.missing, counts.included), (1, 0));
}
#[test]
fn missing_duplicate_or_orphan_file_reference_cannot_finish() {
    let (h, key, cipher) = remote();
    let mut missing = Builder::new(Vec::new(), 1, 1).unwrap();
    missing.message(&h).unwrap();
    assert!(missing.finish().is_err());
    let mut b = Builder::new(Vec::new(), 1, 2).unwrap();
    b.message(&h).unwrap();
    b.file(&key, Presence::Included, &mut cipher.as_slice())
        .unwrap();
    assert!(b
        .file(&key, Presence::Expired, &mut std::io::empty())
        .is_err());
    assert!(b.finish().is_err());
    let mut b = Builder::new(Vec::new(), 1, 1).unwrap();
    b.message(&h).unwrap();
    let mut orphan = key;
    orphan.message_id = "not-linked".into();
    assert!(b
        .file(&orphan, Presence::Expired, &mut std::io::empty())
        .is_err());
}
#[test]
fn partial_trailing_or_old_draft_schema_rejects() {
    let (h, key, cipher) = remote();
    let mut b = Builder::new(Vec::new(), 1, 1).unwrap();
    b.message(&h).unwrap();
    b.file(&key, Presence::Included, &mut cipher.as_slice())
        .unwrap();
    let archive = b.finish().unwrap();
    for n in [0, 7, 16, archive.len() - 1] {
        assert!(history_archive::parse_into(&archive[..n], &mut Sink::default(), "7").is_err());
    }
    let mut tail = archive.clone();
    tail.push(1);
    assert!(history_archive::parse_into(tail.as_slice(), &mut Sink::default(), "7").is_err());
    let mut old = archive;
    old[7] = b'3';
    assert!(history_archive::parse_into(old.as_slice(), &mut Sink::default(), "7").is_err());
}
#[test]
fn hundred_thousand_portable_messages_stream_without_transcript_snapshot() {
    use std::os::unix::net::UnixStream;
    let (reader, writer) = UnixStream::pair().unwrap();
    std::thread::scope(|scope| {
        let producer = scope.spawn(|| {
            let mut b = Builder::new(writer, 100_000, 0).unwrap();
            for n in 0..100_000 {
                let mut h = message();
                h.message_id = n.to_string();
                h.protection = Protection::LegacyServer as i32;
                h.e2ee_logical_id = None;
                b.message(&h).unwrap();
            }
            b.finish().unwrap();
        });
        let counts = history_archive::parse_into(reader, &mut Sink::default(), "7").unwrap();
        assert_eq!(counts.messages, 100_000);
        producer.join().unwrap();
    });
}

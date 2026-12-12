/*
 * chrono-protocol
 * history_roster_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use chrono_protocol_media::{
    history_archive::{self, HistoryMessage},
    history_roster_archive::{self as roster, Builder, HistoryConversation},
    Result,
};
use prost::Message;
fn conversation(thread: &str) -> HistoryConversation {
    HistoryConversation {
        version: 1,
        thread_id: thread.into(),
        peer_user_id: Some("legacy-peer:123".into()),
        connection_id: Some("legacy-connection:456".into()),
        display_name: "public dummy person".into(),
        avatar_asset_reference: Some("asset:dummy-v2".into()),
        relationship: 1,
        archived_status: 2,
        created_at_utc_micros: Some(1_792_800_001_234_567),
    }
}
fn message(thread: &str, id: &str) -> HistoryMessage {
    let mut value = HistoryMessage::default();
    value.version = 1;
    value.thread_id = thread.into();
    value.message_id = id.into();
    value.sender_state = 1;
    value.sender_user_id = Some("peer".into());
    value.body = Some("public dummy".into());
    value.message_kind = 1;
    value.protection = 3;
    value.delivery = 1;
    value
}
#[derive(Default)]
struct Sink {
    conversations: usize,
    messages: usize,
}
impl history_archive::HistorySink for Sink {
    fn message(&mut self, _: &HistoryMessage) -> Result<()> {
        self.messages += 1;
        Ok(())
    }
}
impl roster::HistorySink for Sink {
    fn conversation(&mut self, _: &HistoryConversation) -> Result<()> {
        self.conversations += 1;
        Ok(())
    }
}

#[test]
fn roster_roundtrip_keeps_opaque_identity_and_disconnected_conversation_without_messages() {
    let value = conversation("old:thread");
    let bytes = value.encode_to_vec();
    let decoded = HistoryConversation::decode_canonical(&bytes).unwrap();
    assert_eq!(decoded.thread_id, value.thread_id);
    assert_eq!(decoded.archived_status, 2);
    assert_eq!(decoded.created_at_utc_micros, value.created_at_utc_micros);
    let mut builder = Builder::new(Vec::new(), 1, 0, 0).unwrap();
    builder.conversation(&value).unwrap();
    let mut sink = Sink::default();
    let counts =
        roster::parse_into(builder.finish().unwrap().as_slice(), &mut sink, "owner").unwrap();
    assert_eq!(counts.conversations, 1);
    assert_eq!(counts.history.messages, 0);
    assert_eq!(sink.conversations, 1);
}
#[test]
fn private_roster_rejects_unknown_duplicate_or_nonminimal_pb_and_signed_urls() {
    let good = conversation("thread");
    let mut bytes = good.encode_to_vec();
    bytes.extend_from_slice(&[0x50, 0x01]);
    assert!(HistoryConversation::decode_canonical(&bytes).is_err());
    let mut bytes = good.encode_to_vec();
    bytes.extend_from_slice(&[0x08, 0x01]);
    assert!(HistoryConversation::decode_canonical(&bytes).is_err());
    let encoded = good.encode_to_vec();
    let mut nonminimal = vec![0x08, 0x81, 0x00];
    nonminimal.extend_from_slice(&encoded[2..]);
    assert!(HistoryConversation::decode_canonical(&nonminimal).is_err());
    let mut bad = good.clone();
    bad.avatar_asset_reference = Some("https://example.invalid/avatar?token=private".into());
    assert!(bad.validate().is_err());
    bad.avatar_asset_reference = Some("/private/tmp/avatar.png".into());
    assert!(bad.validate().is_err());
    bad.avatar_asset_reference = None;
    bad.archived_status = 0;
    assert!(bad.validate().is_err());
}
#[test]
fn schema05_and_schema04_remain_strictly_separate() {
    let mut builder = Builder::new(Vec::new(), 1, 1, 0).unwrap();
    builder.conversation(&conversation("thread")).unwrap();
    builder.message(&message("thread", "1")).unwrap();
    let bytes = builder.finish().unwrap();
    let mut sink = Sink::default();
    let counts = roster::parse_into(bytes.as_slice(), &mut sink, "owner").unwrap();
    assert_eq!(counts.history.messages, 1);
    assert!(history_archive::parse_into(bytes.as_slice(), &mut Sink::default(), "owner").is_err());
    let old = history_archive::Builder::new(Vec::new(), 0, 0)
        .unwrap()
        .finish()
        .unwrap();
    assert!(roster::parse_into(old.as_slice(), &mut Sink::default(), "owner").is_err());
    let mut trailing = bytes;
    trailing.push(0);
    assert!(roster::parse_into(trailing.as_slice(), &mut Sink::default(), "owner").is_err());
}
#[test]
fn orphan_messages_duplicate_rosters_and_early_messages_poison_builder() {
    let mut builder = Builder::new(Vec::new(), 1, 1, 0).unwrap();
    builder.conversation(&conversation("thread")).unwrap();
    assert!(builder.message(&message("orphan", "1")).is_err());
    assert!(builder.finish().is_err());
    let mut builder = Builder::new(Vec::new(), 2, 0, 0).unwrap();
    builder.conversation(&conversation("thread")).unwrap();
    assert!(builder.conversation(&conversation("thread")).is_err());
    assert!(builder.finish().is_err());
    let mut builder = Builder::new(Vec::new(), 1, 1, 0).unwrap();
    assert!(builder.message(&message("thread", "1")).is_err());
    assert!(builder.conversation(&conversation("thread")).is_err());
}
#[test]
fn parser_rejects_orphan_even_when_bytes_bypass_builder_and_count_limits_are_bounded() {
    let mut builder = Builder::new(Vec::new(), 1, 1, 0).unwrap();
    builder.conversation(&conversation("thread")).unwrap();
    builder.message(&message("thread", "1")).unwrap();
    let mut bytes = builder.finish().unwrap();
    let needle = b"thread";
    let last = bytes
        .windows(needle.len())
        .rposition(|v| v == needle)
        .unwrap();
    bytes[last..last + needle.len()].copy_from_slice(b"orphan");
    assert!(roster::parse_into(bytes.as_slice(), &mut Sink::default(), "owner").is_err());
    bytes[8..12].copy_from_slice(&10_001_u32.to_be_bytes());
    assert!(roster::parse_into(bytes.as_slice(), &mut Sink::default(), "owner").is_err());
}
#[test]
fn hundred_thousand_messages_and_thousand_rosters_stream_without_full_body_snapshot() {
    let (read, write) = std::os::unix::net::UnixStream::pair().unwrap();
    let producer = std::thread::spawn(move || {
        let mut builder = Builder::new(write, 1000, 100_000, 0).unwrap();
        for id in 0..1000 {
            builder
                .conversation(&conversation(&format!("thread:{id}")))
                .unwrap();
        }
        for id in 0..100_000 {
            builder
                .message(&message(&format!("thread:{}", id % 1000), &id.to_string()))
                .unwrap();
        }
        builder.finish().unwrap();
    });
    let counts = roster::parse_into(read, &mut Sink::default(), "owner").unwrap();
    producer.join().unwrap();
    assert_eq!(counts.history.messages, 100_000);
    assert_eq!(counts.conversations, 1000);
}

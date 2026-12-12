/*
 * chrono-protocol
 * history_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use chrono_protocol_codec::history::*;
use prost::Message;
fn message() -> HistoryMessage {
    let mut value = HistoryMessage::default();
    value.version = 1;
    value.thread_id = "123".into();
    value.message_id = "456".into();
    value.sender_state = SenderState::Known as i32;
    value.sender_user_id = Some("789".into());
    value.message_kind = MessageKind::Text as i32;
    value.protection = Protection::LegacyServer as i32;
    value.delivery = Delivery::Sent as i32;
    value
}
#[test]
fn all_history_fields_optional_values_and_legacy_ids_roundtrip() {
    let mut value = message();
    value.client_message_id = Some("A1B2C3D4-1111-2222-3333-123456789ABC".into());
    value.body = Some("".into());
    value.reply_to_message_id = Some("21".into());
    value.forward_from_message_id = Some("22".into());
    value.created_at_utc_micros = Some(-1234567890123);
    value.edited_at_utc_micros = Some(1792800000123456);
    value.deleted_at_utc_micros = Some(1792800000654321);
    value.expected_attachment_count = Some(3);
    let mut reply = ReplyPreview::default();
    reply.message_id = "21".into();
    reply.sender_state = SenderState::Unknown as i32;
    reply.body = None;
    reply.deleted_at_utc_micros = Some(1792800000123456);
    reply.attachment_count = 2;
    reply.sender_deleted = Some(false);
    value.reply_preview = Some(reply);
    value.reactions = vec![Reaction {
        emoji: "❤️".into(),
        count: 3,
        reacted_by_owner: true,
    }];
    let bytes = value.encode_to_vec();
    let decoded = HistoryMessage::decode_canonical(&bytes).unwrap();
    assert!(value == decoded);
    assert!(decoded.is_own("789"));
    assert!(!decoded.is_own("other"));
    value.body = None;
    assert!(HistoryMessage::decode_canonical(&value.encode_to_vec())
        .unwrap()
        .body
        .is_none());
}
#[test]
fn unknown_sender_is_never_restore_owner() {
    let mut value = message();
    value.sender_state = SenderState::Unknown as i32;
    value.sender_user_id = None;
    value.validate().unwrap();
    assert!(!value.is_own("789"));
    value.sender_user_id = Some("789".into());
    value.validate().unwrap();
    assert!(!value.is_own("789"));
    value.sender_user_id = Some("".into());
    assert!(value.validate().is_err());
}
#[test]
fn drafts_preserve_pending_state_without_live_outbox() {
    let mut value = message();
    value.delivery = Delivery::DraftPending as i32;
    value.draft_attachments = vec![DraftAttachment {
        local_attachment_id: "local-1".into(),
        file_name: "draft.txt".into(),
        mime_type: "text/plain".into(),
        plaintext_length: 0,
        width: 0,
        height: 0,
    }];
    value.validate_for_owner("789").unwrap();
    assert!(value.validate_for_owner("other").is_err());
    let round = HistoryMessage::decode_canonical(&value.encode_to_vec()).unwrap();
    assert_eq!(round.delivery, Delivery::DraftPending as i32);
    value.delivery = Delivery::DraftFailed as i32;
    value.validate().unwrap();
    value.delivery = Delivery::Sent as i32;
    assert!(value.validate().is_err());
}
#[test]
fn call_log_requires_server_origin_and_no_pending_delivery() {
    let mut value = message();
    value.message_kind = MessageKind::ServerCallLog as i32;
    assert!(value.validate().is_err());
    value.protection = Protection::ServerCallLog as i32;
    value.validate().unwrap();
    value.protection = Protection::ClientE2ee as i32;
    assert!(value.validate().is_err());
    value.protection = Protection::ServerCallLog as i32;
    value.delivery = Delivery::DraftPending as i32;
    assert!(value.validate().is_err());
}
#[test]
fn e2ee_sent_history_requires_nonzero_logical_uuid() {
    let mut value = message();
    value.protection = Protection::ClientE2ee as i32;
    assert!(value.validate().is_err());
    value.e2ee_logical_id = Some(vec![1; 16]);
    value.validate().unwrap();
    value.e2ee_logical_id = Some(vec![0; 16]);
    assert!(value.validate().is_err());
}
#[test]
fn malformed_enum_id_count_and_duplicate_reactions_reject() {
    let value = message();
    for which in 0..7 {
        let mut bad = value.clone();
        match which {
            0 => bad.message_kind = 0,
            1 => bad.protection = 99,
            2 => bad.delivery = 0,
            3 => bad.message_id = "../bad".into(),
            4 => bad.expected_attachment_count = Some(7),
            5 => {
                bad.reactions = vec![Reaction {
                    emoji: "❤️".into(),
                    count: 0,
                    reacted_by_owner: false,
                }]
            }
            _ => {
                bad.reactions = vec![
                    Reaction {
                        emoji: "❤️".into(),
                        count: 1,
                        reacted_by_owner: false
                    };
                    2
                ]
            }
        };
        assert!(bad.validate().is_err());
    }
}
#[test]
fn unknown_duplicate_nonminimal_and_oversized_protobuf_reject() {
    let value = message();
    let canonical = value.encode_to_vec();
    let mut unknown = canonical.clone();
    unknown.extend_from_slice(&[0xf8, 0x07, 1]);
    assert!(HistoryMessage::decode_canonical(&unknown).is_err());
    let mut duplicate = canonical.clone();
    duplicate.extend_from_slice(&[8, 1]);
    assert!(HistoryMessage::decode_canonical(&duplicate).is_err());
    let mut nonminimal = canonical.clone();
    assert_eq!(&nonminimal[..2], &[8, 1]);
    nonminimal.splice(1..2, [0x81, 0]);
    assert!(HistoryMessage::decode_canonical(&nonminimal).is_err());
    assert!(HistoryMessage::decode_canonical(&vec![0; MAX_HISTORY_RECORD + 1]).is_err());
}

#[test]
fn repeated_empty_fields_are_rejected_before_protobuf_allocation() {
    // Canonical wire tag 17, empty nested attachment, repeated within input budget.
    let bytes = [0x8a, 0x01, 0x00].repeat(10_000);
    assert!(bytes.len() < MAX_HISTORY_RECORD);
    assert!(HistoryMessage::decode_canonical(&bytes).is_err());
}

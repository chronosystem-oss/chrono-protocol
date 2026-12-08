/*
 * chrono-protocol
 * history06_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/27.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Host contract tests only; no native archive or OS integration claim.
use prost::Message;
use chrono_protocol_codec::{history::*, history06::*};

// Fixed v1 wire bytes, not generated through the current encoder. Body absent,
// legacy server sent message, IDs 123/456/789, no attachments or MLS context.
const LEGACY_V1_RAW: &[u8] = &[
    8, 1, 18, 3, 49, 50, 51, 26, 3, 52, 53, 54, 42, 3, 55, 56, 57, 72, 3,
];
fn limits() -> LegacyLimits {
    LegacyLimits {
        original_bytes: 10 * 1024 * 1024,
        preview_bytes: 1024 * 1024,
    }
}
fn missing(role: LegacyRole) -> LegacyRepresentation {
    LegacyRepresentation {
        role: role as i32,
        included: None,
        missing: Some(LegacyMissing {
            reason: LegacyMissingReason::NotCached as i32,
        }),
    }
}
fn included(role: LegacyRole, token: u8) -> LegacyRepresentation {
    LegacyRepresentation {
        role: role as i32,
        missing: None,
        included: Some(LegacyIncluded {
            local_reference: vec![token; 16],
            measured_length: 70,
            measured_sha256: vec![7; 32],
        }),
    }
}
fn candidate() -> History06Message {
    let mut common = HistoryMessage::decode_canonical(LEGACY_V1_RAW).unwrap();
    common.expected_attachment_count = Some(1);
    History06Message {
        schema_version: ARCHIVE_SCHEMA,
        common_history_v1: common.encode_to_vec(),
        archive_local_id: vec![2; 16],
        legacy_origin: LegacyAttachmentOrigin::ServerHistory as i32,
        unresolved_attachment_count: 0,
        legacy_attachments: vec![LegacyAttachment {
            original_attachment_id: "添付-old-1".into(),
            file_name: "photo.png".into(),
            mime_type: "image/png".into(),
            declared_length: Some(70),
            historical_sha256: None,
            width: 1,
            height: 1,
            original: Some(missing(LegacyRole::Original)),
            preview: None,
        }],
    }
}
#[test]
fn old_v1_raw_is_unchanged_and_06_05_mutually_reject_message_formats() {
    assert!(HistoryMessage::decode_canonical(LEGACY_V1_RAW).is_ok());
    assert!(History06Message::decode_canonical(LEGACY_V1_RAW, limits()).is_err());
    let value = candidate();
    let bytes = value.encode_to_vec();
    assert!(History06Message::decode_canonical(&bytes, limits()).is_ok());
    assert!(HistoryMessage::decode_canonical(&bytes).is_err());
    // Native archive header dispatch must additionally test STHIST05/STHIST06.
    // This test is deliberately only the portable-message boundary.
}
#[test]
fn missing_needs_no_key_digest_logical_or_binding_context() {
    let value = candidate();
    let common = value.validate(limits()).unwrap();
    assert!(common.e2ee_logical_id.is_none() && common.media_binding_context.is_none());
    assert!(value.legacy_attachments[0]
        .original
        .as_ref()
        .unwrap()
        .included
        .is_none());
    assert!(value
        .binding_for(0, LegacyRole::Original, limits())
        .is_err());
    assert!(common.attachments.is_empty());
}
#[test]
fn original_and_preview_presence_are_independent() {
    let mut value = candidate();
    value.legacy_attachments[0].preview = Some(included(LegacyRole::Preview, 4));
    value.validate(limits()).unwrap();
    assert!(value
        .binding_for(0, LegacyRole::Original, limits())
        .is_err());
    assert!(value.binding_for(0, LegacyRole::Preview, limits()).is_ok());
    value.legacy_attachments[0].original = Some(included(LegacyRole::Original, 3));
    value.validate(limits()).unwrap();
    value.legacy_attachments[0].preview.as_mut().unwrap().role = LegacyRole::Original as i32;
    assert!(value.validate(limits()).is_err());
}
#[test]
fn included_and_missing_are_exclusive_and_reference_is_unique() {
    let mut value = candidate();
    value.legacy_attachments[0]
        .original
        .as_mut()
        .unwrap()
        .included = included(LegacyRole::Original, 3).included.clone();
    assert!(value.validate(limits()).is_err());
    value.legacy_attachments[0].original = Some(included(LegacyRole::Original, 3));
    value.legacy_attachments[0].preview = Some(included(LegacyRole::Preview, 3));
    assert!(value.validate(limits()).is_err());
    value.legacy_attachments[0]
        .preview
        .as_mut()
        .unwrap()
        .included
        .as_mut()
        .unwrap()
        .local_reference = vec![4; 16];
    value.validate(limits()).unwrap();
    value.legacy_attachments[0]
        .original
        .as_mut()
        .unwrap()
        .included
        .as_mut()
        .unwrap()
        .measured_sha256
        .clear();
    assert!(value.validate(limits()).is_err());
}
#[test]
fn measured_length_and_historical_checksum_cannot_be_invented() {
    let mut value = candidate();
    value.legacy_attachments[0].original = Some(included(LegacyRole::Original, 3));
    value.legacy_attachments[0].historical_sha256 = Some(vec![7; 32]);
    value.validate(limits()).unwrap();
    value.legacy_attachments[0].declared_length = Some(71);
    assert!(value.validate(limits()).is_err());
    value.legacy_attachments[0].declared_length = Some(70);
    value.legacy_attachments[0].historical_sha256 = Some(vec![8; 32]);
    assert!(value.validate(limits()).is_err());
}
#[test]
fn synthetic_original_mls_routing_is_rejected_for_legacy() {
    let mut value = candidate();
    let mut common = value.validate(limits()).unwrap();
    common.e2ee_logical_id = Some(vec![9; 16]);
    value.common_history_v1 = common.encode_to_vec();
    assert!(value.validate(limits()).is_err());
}
#[test]
fn orphan_preserves_pending_protection_delivery_and_owner_constraint() {
    for delivery in [Delivery::DraftPending, Delivery::DraftFailed] {
        let mut value = candidate();
        let mut common = value.validate(limits()).unwrap();
        common.protection = Protection::ClientE2ee as i32;
        common.delivery = delivery as i32;
        value.common_history_v1 = common.encode_to_vec();
        value.legacy_origin = LegacyAttachmentOrigin::OrphanPending as i32;
        let checked = value.validate_for_owner("789", limits()).unwrap();
        assert_eq!(checked.delivery, delivery as i32);
        assert_eq!(checked.protection, Protection::ClientE2ee as i32);
        assert!(value.validate_for_owner("other", limits()).is_err());
        value.legacy_origin = LegacyAttachmentOrigin::ServerHistory as i32;
        assert!(value.validate(limits()).is_err());
    }
}
#[test]
fn metadata_absent_slots_are_counts_not_fabricated_attachment_ids() {
    let mut value = candidate();
    let mut common = value.validate(limits()).unwrap();
    common.protection = Protection::ClientE2ee as i32;
    common.delivery = Delivery::DraftFailed as i32;
    common.expected_attachment_count = Some(2);
    value.common_history_v1 = common.encode_to_vec();
    value.legacy_origin = LegacyAttachmentOrigin::OrphanPending as i32;
    assert!(value.validate(limits()).is_err());
    value.unresolved_attachment_count = 1;
    value.validate_for_owner("789", limits()).unwrap();
    value.unresolved_attachment_count = 2;
    assert!(value.validate(limits()).is_err());
}
#[test]
fn binding_changes_for_archive_message_role_and_reference() {
    let mut value = candidate();
    value.legacy_attachments[0].original = Some(included(LegacyRole::Original, 3));
    value.legacy_attachments[0].preview = Some(included(LegacyRole::Preview, 4));
    let original = value
        .binding_for(0, LegacyRole::Original, limits())
        .unwrap();
    assert_ne!(
        original.as_bytes(),
        value
            .binding_for(0, LegacyRole::Preview, limits())
            .unwrap()
            .as_bytes()
    );
    value.archive_local_id = vec![5; 16];
    assert_ne!(
        original.as_bytes(),
        value
            .binding_for(0, LegacyRole::Original, limits())
            .unwrap()
            .as_bytes()
    );
    let mut common = value.validate(limits()).unwrap();
    common.message_id = "999".into();
    value.common_history_v1 = common.encode_to_vec();
    assert_ne!(
        original.as_bytes(),
        value
            .binding_for(0, LegacyRole::Original, limits())
            .unwrap()
            .as_bytes()
    );
}
#[test]
fn canonical_unknown_fields_and_duplicate_fields_are_rejected() {
    let value = candidate();
    let bytes = value.encode_to_vec();
    let mut unknown = bytes.clone();
    unknown.extend_from_slice(&[248, 1, 1]);
    assert!(History06Message::decode_canonical(&unknown, limits()).is_err());
    let mut duplicate = bytes;
    duplicate.extend_from_slice(&[8, 6]);
    assert!(History06Message::decode_canonical(&duplicate, limits()).is_err());
}
#[test]
fn limits_body_and_path_metadata_validation_are_retained() {
    let mut value = candidate();
    value.legacy_attachments[0].file_name = "../escape".into();
    assert!(value.validate(limits()).is_err());
    value.legacy_attachments[0].file_name = "ok.png".into();
    value.legacy_attachments[0].original_attachment_id = "../../etc/passwd".into();
    assert!(value.validate(limits()).is_err());
    value.legacy_attachments[0].original_attachment_id = "旧ID".into();
    let mut common = value.validate(limits()).unwrap();
    common.body = Some("a".repeat(8193));
    value.common_history_v1 = common.encode_to_vec();
    assert!(value.validate(limits()).is_err());
    let mut value = candidate();
    value.legacy_attachments[0].original = Some(included(LegacyRole::Original, 3));
    assert!(value
        .validate(LegacyLimits {
            original_bytes: 69,
            preview_bytes: 10
        })
        .is_err());
    assert!(value
        .validate(LegacyLimits {
            original_bytes: 0,
            preview_bytes: 10
        })
        .is_err());
}

#[test]
fn repeated_empty_records_and_reactions_are_bounded_before_prost_decode() {
    let mut value = candidate();
    value.legacy_attachments = vec![LegacyAttachment::default(); 8192];
    let bytes = value.encode_to_vec();
    assert!(bytes.len() < MAX_HISTORY06_RECORD);
    assert!(History06Message::decode_canonical(&bytes, limits()).is_err());
    let mut value = candidate();
    let mut common = HistoryMessage::decode_canonical(LEGACY_V1_RAW).unwrap();
    common.reactions = vec![Reaction::default(); 8192];
    value.common_history_v1 = common.encode_to_vec();
    assert!(value.common_history_v1.len() < MAX_HISTORY_RECORD);
    assert!(History06Message::decode_canonical(&value.encode_to_vec(), limits()).is_err());
    assert!(value.validate(limits()).is_err());
    let mut common = HistoryMessage::decode_canonical(LEGACY_V1_RAW).unwrap();
    common.draft_attachments = vec![DraftAttachment::default(); 7];
    value.common_history_v1 = common.encode_to_vec();
    assert!(History06Message::decode_canonical(&value.encode_to_vec(), limits()).is_err());
}

#[test]
fn malformed_lengths_varints_and_unknown_wire_types_reject_without_panicking() {
    for bytes in [
        vec![],
        vec![0],
        vec![8, 0x86, 0],
        vec![8, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 2],
        vec![18, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 1],
        vec![18, 1],
        vec![13, 1, 2, 3, 4],
        vec![0xff; 10],
        vec![8, 7],
    ] {
        assert!(History06Message::decode_canonical(&bytes, limits()).is_err());
    }
    assert!(
        History06Message::decode_canonical(&vec![0; MAX_HISTORY06_RECORD + 1], limits()).is_err()
    );
    let value = candidate();
    assert!(value
        .binding_for(usize::MAX, LegacyRole::Original, limits())
        .is_err());
}

#[test]
fn origin_protection_delivery_kind_matrix_is_explicit() {
    for origin in [0, 1, 2, 99] {
        for protection in [1, 2, 3, 99] {
            for delivery in [1, 2, 3, 99] {
                for kind in [1, 2, 99] {
                    let mut value = candidate();
                    let mut common = HistoryMessage::decode_canonical(LEGACY_V1_RAW).unwrap();
                    common.expected_attachment_count = Some(1);
                    common.protection = protection;
                    common.delivery = delivery;
                    common.message_kind = kind;
                    value.common_history_v1 = common.encode_to_vec();
                    value.legacy_origin = origin;
                    let expected = kind == 1
                        && ((origin == 1 && protection == 3 && delivery == 1)
                            || (origin == 2 && protection == 1 && [2, 3].contains(&delivery)));
                    assert_eq!(value.validate(limits()).is_ok(), expected);
                }
            }
        }
    }
    let mut normal = candidate();
    normal.legacy_attachments.clear();
    normal.legacy_origin = 0;
    assert!(normal.validate(limits()).is_ok());
    normal.legacy_origin = 99;
    assert!(normal.validate(limits()).is_err());
}

#[test]
fn missing_unknown_reason_neither_presence_and_invalid_role_or_digest_reject() {
    for role in [0, 3, 5, 99] {
        let mut value = candidate();
        value.legacy_attachments[0].original.as_mut().unwrap().role = role;
        assert!(value.validate(limits()).is_err());
    }
    for reason in [0, 4, 99] {
        let mut value = candidate();
        value.legacy_attachments[0]
            .original
            .as_mut()
            .unwrap()
            .missing
            .as_mut()
            .unwrap()
            .reason = reason;
        assert!(value.validate(limits()).is_err());
    }
    let mut value = candidate();
    value.legacy_attachments[0]
        .original
        .as_mut()
        .unwrap()
        .missing = None;
    assert!(value.validate(limits()).is_err());
    for digest_length in [0, 31, 33] {
        let mut value = candidate();
        let mut bytes = included(LegacyRole::Original, 3);
        bytes.included.as_mut().unwrap().measured_sha256 = vec![7; digest_length];
        value.legacy_attachments[0].original = Some(bytes);
        assert!(value.validate(limits()).is_err());
    }
    for reference in [vec![0; 16], vec![1; 15], vec![1; 17]] {
        let mut value = candidate();
        let mut bytes = included(LegacyRole::Original, 3);
        bytes.included.as_mut().unwrap().local_reference = reference;
        value.legacy_attachments[0].original = Some(bytes);
        assert!(value.validate(limits()).is_err());
    }
}

#[test]
fn measured_facts_and_origin_are_part_of_archive_binding() {
    let mut value = candidate();
    value.legacy_attachments[0].original = Some(included(LegacyRole::Original, 3));
    value.legacy_attachments[0].declared_length = None;
    let before = value
        .binding_for(0, LegacyRole::Original, limits())
        .unwrap();
    value.legacy_attachments[0]
        .original
        .as_mut()
        .unwrap()
        .included
        .as_mut()
        .unwrap()
        .measured_sha256 = vec![8; 32];
    assert_ne!(
        before.as_bytes(),
        value
            .binding_for(0, LegacyRole::Original, limits())
            .unwrap()
            .as_bytes()
    );
    value.legacy_attachments[0]
        .original
        .as_mut()
        .unwrap()
        .included
        .as_mut()
        .unwrap()
        .measured_sha256 = vec![7; 32];
    value.legacy_attachments[0]
        .original
        .as_mut()
        .unwrap()
        .included
        .as_mut()
        .unwrap()
        .measured_length = 71;
    assert_ne!(
        before.as_bytes(),
        value
            .binding_for(0, LegacyRole::Original, limits())
            .unwrap()
            .as_bytes()
    );
    value.legacy_attachments[0]
        .original
        .as_mut()
        .unwrap()
        .included
        .as_mut()
        .unwrap()
        .measured_length = 70;
    let mut common = value.validate(limits()).unwrap();
    common.protection = Protection::ClientE2ee as i32;
    common.delivery = Delivery::DraftFailed as i32;
    value.common_history_v1 = common.encode_to_vec();
    value.legacy_origin = LegacyAttachmentOrigin::OrphanPending as i32;
    assert_ne!(
        before.as_bytes(),
        value
            .binding_for(0, LegacyRole::Original, limits())
            .unwrap()
            .as_bytes()
    );
}

#[test]
fn unresolved_slots_need_exact_known_count_and_never_replace_descriptors() {
    let mut value = candidate();
    value.legacy_attachments.clear();
    value.unresolved_attachment_count = 1;
    value.validate(limits()).unwrap();
    assert!(value
        .binding_for(0, LegacyRole::Original, limits())
        .is_err());
    value.unresolved_attachment_count = u32::MAX;
    assert!(value.validate(limits()).is_err());
    value.unresolved_attachment_count = 1;
    let mut common = HistoryMessage::decode_canonical(LEGACY_V1_RAW).unwrap();
    value.common_history_v1 = common.encode_to_vec();
    assert!(value.validate(limits()).is_err());
    common.expected_attachment_count = Some(2);
    value.common_history_v1 = common.encode_to_vec();
    assert!(value.validate(limits()).is_err());
}

#[test]
fn nested_noncanonical_protobuf_and_mime_with_empty_components_reject() {
    fn varint(mut value: usize, out: &mut Vec<u8>) {
        while value >= 128 {
            out.push((value as u8 & 0x7f) | 0x80);
            value >>= 7;
        }
        out.push(value as u8);
    }
    fn field(tag: u8, bytes: &[u8], out: &mut Vec<u8>) {
        out.push(tag);
        varint(bytes.len(), out);
        out.extend_from_slice(bytes);
    }
    let value = candidate();
    // Unknown, nonminimal and duplicate fields are rejected inside the nested
    // missing message too; enclosing lengths themselves remain canonical.
    for bad_missing in [vec![248, 1, 1], vec![8, 130, 0], vec![8, 2, 8, 2]] {
        let mut descriptor = value.legacy_attachments[0].encode_to_vec();
        assert!(descriptor.ends_with(&[66, 2, 26, 0]));
        descriptor.truncate(descriptor.len() - 4);
        let mut bad_representation = Vec::new();
        field(26, &bad_missing, &mut bad_representation);
        field(66, &bad_representation, &mut descriptor);
        let mut wire = vec![8, 6];
        field(18, &value.common_history_v1, &mut wire);
        field(26, &value.archive_local_id, &mut wire);
        field(34, &descriptor, &mut wire);
        assert!(History06Message::decode_canonical(&wire, limits()).is_err());
    }
    for mime in ["/", "/png", "image/", "image/png/more"] {
        let mut value = candidate();
        value.legacy_attachments[0].mime_type = mime.into();
        assert!(value.validate(limits()).is_err());
    }
}

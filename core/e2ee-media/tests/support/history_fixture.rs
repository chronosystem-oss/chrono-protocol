/*
 * chrono-protocol
 * history_fixture.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Public dummy archive04 fixture. No product data or runtime keys accepted.
use chrono_protocol_codec::{
    history::{Delivery, DraftAttachment, MessageKind, Protection, ReplyPreview, SenderState},
    ThumbnailManifest,
};
use chrono_protocol_media::{
    archive::{AttachmentManifest, Presence},
    history_archive::{Builder, FileReference, HistoryMessage, Kind},
    *,
};
use std::{io::Write, os::unix::fs::OpenOptionsExt, path::Path};
const PNG: &[u8] = include_bytes!("../../tests/fixtures/dummy-one-pixel.png");
fn base(id: &str) -> HistoryMessage {
    let mut value = HistoryMessage::default();
    value.version = 1;
    value.thread_id = "123".into();
    value.message_id = id.into();
    value.sender_state = SenderState::Known as i32;
    value.sender_user_id = Some("history-fixture-peer".into());
    value.message_kind = MessageKind::Text as i32;
    value.protection = Protection::ClientE2ee as i32;
    value.delivery = Delivery::Sent as i32;
    value
}
fn encrypted(png: &[u8], key: u8, repr: u8) -> (Vec<u8>, Binding) {
    let mut binding = Binding([0; 65]);
    binding.0[0] = 3;
    binding.0[1..17].fill(0x22);
    binding.0[17..33].fill(0x33);
    binding.0[33..49].fill(0x44);
    binding.0[49..].fill(repr);
    let mut cipher = Vec::new();
    seal(
        png,
        &mut cipher,
        &[key; 32],
        &binding,
        Purpose::Media,
        png.len() as u64,
    )
    .unwrap();
    (cipher, binding)
}
pub fn write(dir: &Path) -> std::result::Result<(), Box<dyn std::error::Error>> {
    write_with_images(dir, PNG, PNG)
}
pub fn write_with_images(
    dir: &Path,
    original_png: &[u8],
    preview_png: &[u8],
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    if !dir.is_absolute()
        || !dir.to_string_lossy().contains("safetap-e2ee-history04-")
        || dir.is_symlink()
    {
        return Err("invalid fixture directory".into());
    }
    let (original, binding) = encrypted(original_png, 0x66, 0x55);
    let (preview, _) = encrypted(preview_png, 0x77, 0x56);
    let mut sent = base("456");
    sent.body = Some("dummy history04 body".into());
    sent.client_message_id = Some("A1B2C3D4-1111-2222-3333-123456789ABC".into());
    sent.e2ee_logical_id = Some(vec![0x44; 16]);
    sent.media_binding_context = Some(binding.0[..49].to_vec());
    sent.created_at_utc_micros = Some(1_792_800_000_123_456);
    sent.edited_at_utc_micros = Some(1_792_800_001_234_567);
    sent.expected_attachment_count = Some(1);
    sent.reply_preview = Some(ReplyPreview {
        message_id: "legacy:21".into(),
        sender_state: SenderState::Unknown as i32,
        sender_user_id: None,
        body: None,
        deleted_at_utc_micros: Some(1_792_800_000_000_000),
        attachment_count: 2,
        sender_deleted: Some(true),
    });
    sent.attachments = vec![AttachmentManifest {
        blob_id: vec![0x61; 16],
        representation_id: vec![0x55; 16],
        content_key: vec![0x66; 32],
        cipher_sha256: ciphertext_digest(original.as_slice()).unwrap().to_vec(),
        plaintext_length: original_png.len() as u64,
        file_name: "fixture.png".into(),
        mime_type: "image/png".into(),
        width: 1,
        height: 1,
        duration_ms: 0,
        format_version: 1,
        thumbnail: Some(Box::new(ThumbnailManifest {
            blob_id: vec![0x62; 16],
            representation_id: vec![0x56; 16],
            content_key: vec![0x77; 32],
            cipher_sha256: ciphertext_digest(preview.as_slice()).unwrap().to_vec(),
            plaintext_length: preview_png.len() as u64,
            width: 1,
            height: 1,
            mime_type: "image/png".into(),
        })),
    }];
    let mut draft = base("draft-457");
    draft.sender_user_id = Some("11111111111111111111111111111111".into());
    draft.body = Some("private restored draft".into());
    draft.client_message_id = Some("11111111-2222-3333-4444-555555555555".into());
    draft.delivery = Delivery::DraftPending as i32;
    draft.draft_attachments = vec![DraftAttachment {
        local_attachment_id: "draft-file-1".into(),
        file_name: "draft.txt".into(),
        mime_type: "text/plain".into(),
        plaintext_length: 5,
        width: 0,
        height: 0,
    }];
    draft.expected_attachment_count = Some(1);
    let mut call = base("call-458");
    call.message_kind = MessageKind::ServerCallLog as i32;
    call.protection = Protection::ServerCallLog as i32;
    call.body = Some("{\"callType\":\"voice\",\"status\":\"completed\",\"duration\":5}".into());
    let mut b = Builder::new(Vec::new(), 3, 3).unwrap();
    for h in [&sent, &draft, &call] {
        b.message(h).unwrap();
    }
    for (kind, reference, data) in [
        (Kind::Original, vec![0x55; 16], original),
        (Kind::Preview, vec![0x56; 16], preview),
    ] {
        b.file(
            &FileReference {
                thread_id: sent.thread_id.clone(),
                message_id: sent.message_id.clone(),
                kind,
                reference,
            },
            Presence::Included,
            &mut data.as_slice(),
        )
        .unwrap();
    }
    b.file(
        &FileReference {
            thread_id: draft.thread_id.clone(),
            message_id: draft.message_id.clone(),
            kind: Kind::Draft,
            reference: b"draft-file-1".to_vec(),
        },
        Presence::Included,
        &mut b"draft".as_slice(),
    )
    .unwrap();
    let mut plain = b.finish().unwrap();
    let total = plain.len() as u64;
    let key = archive_key(&[0x55; 32]).unwrap();
    let mut outer = Binding([0x33; 65]);
    outer.0[0] = 3;
    let mut cipher = Vec::new();
    seal(
        plain.as_slice(),
        &mut cipher,
        &key,
        &outer,
        Purpose::Archive,
        total,
    )
    .unwrap();
    plain.fill(0);
    for (name, bytes) in [
        ("history.cipher", cipher.as_slice()),
        (
            "history.digest",
            ciphertext_digest(cipher.as_slice()).unwrap().as_slice(),
        ),
        ("history.length", total.to_be_bytes().as_slice()),
    ] {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(dir.join(name))?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    Ok(())
}

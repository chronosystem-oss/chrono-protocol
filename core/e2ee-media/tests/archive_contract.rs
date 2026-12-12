/*
 * chrono-protocol
 * archive_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use chrono_protocol_media::archive::{self, Attachment, Builder, Message, Presence};
use prost::Message as ProtoMessage;
fn id(n: u128) -> [u8; 16] {
    n.to_be_bytes()
}
fn message(n: u128) -> Message<'static> {
    Message {
        thread: id(1),
        logical: id(n),
        utc_micros: 1_792_800_000_000_000,
        body: "dummy history",
    }
}
fn attachment(n: u128, presence: Presence) -> Attachment {
    Attachment {
        thread: id(1),
        logical: id(1),
        manifest: archive::AttachmentManifest {
            blob_id: id(n).to_vec(),
            representation_id: id(n).to_vec(),
            content_key: id(n).repeat(2),
            cipher_sha256: vec![8; 32],
            plaintext_length: 5,
            file_name: "dummy.bin".into(),
            mime_type: "application/octet-stream".into(),
            width: 0,
            height: 0,
            duration_ms: 0,
            format_version: 1,
            thumbnail: None,
        },
        presence,
        thumbnail_presence: None,
    }
}
fn fixture() -> Vec<u8> {
    let mut builder = Builder::new(Vec::new(), 1, 2).unwrap();
    builder.message(&message(1)).unwrap();
    builder
        .attachment(&attachment(1, Presence::Included), &mut b"dummy".as_slice())
        .unwrap();
    builder
        .attachment(&attachment(2, Presence::Expired), &mut std::io::empty())
        .unwrap();
    builder.finish().unwrap()
}
#[test]
fn archive_counts_included_and_explicit_missing() {
    let result = archive::validate(fixture().as_slice()).unwrap();
    assert_eq!(
        (
            result.messages,
            result.attachments,
            result.included,
            result.missing,
            result.original_bytes
        ),
        (1, 2, 1, 1, 5)
    );
}
#[test]
fn every_truncation_and_trailing_byte_rejected() {
    let data = fixture();
    for n in 0..data.len() {
        assert!(archive::validate(&data[..n]).is_err());
    }
    let mut bad = data;
    bad.push(0);
    assert!(archive::validate(bad.as_slice()).is_err());
}
#[test]
fn unknown_schema_and_record_type_rejected() {
    let mut data = fixture();
    data[0] ^= 1;
    assert!(archive::validate(data.as_slice()).is_err());
    let mut data = fixture();
    data[16] = 3;
    assert!(archive::validate(data.as_slice()).is_err());
}
#[test]
fn duplicate_message_and_orphan_attachment_rejected() {
    let mut builder = Builder::new(Vec::new(), 2, 0).unwrap();
    builder.message(&message(1)).unwrap();
    assert!(builder.message(&message(1)).is_err());
    let mut builder = Builder::new(Vec::new(), 1, 1).unwrap();
    builder.message(&message(2)).unwrap();
    assert!(builder
        .attachment(&attachment(1, Presence::Quota), &mut std::io::empty())
        .is_err());
}

#[test]
fn different_threads_can_share_logical_and_representation_ids() {
    let mut builder = Builder::new(Vec::new(), 2, 2).unwrap();
    let first = message(1);
    let mut second = message(1);
    second.thread = id(2);
    builder.message(&first).unwrap();
    builder.message(&second).unwrap();
    let first_attachment = attachment(1, Presence::Expired);
    let mut second_attachment = attachment(1, Presence::Expired);
    second_attachment.thread = id(2);
    builder
        .attachment(&first_attachment, &mut std::io::empty())
        .unwrap();
    builder
        .attachment(&second_attachment, &mut std::io::empty())
        .unwrap();
    let data = builder.finish().unwrap();
    let result = archive::validate(data.as_slice()).unwrap();
    assert_eq!((result.messages, result.attachments), (2, 2));
}

#[test]
fn attachment_cannot_reference_matching_logical_id_from_another_thread() {
    let mut builder = Builder::new(Vec::new(), 1, 1).unwrap();
    builder.message(&message(1)).unwrap();
    let mut item = attachment(1, Presence::Expired);
    item.thread = id(2);
    assert!(builder.attachment(&item, &mut std::io::empty()).is_err());
}
#[test]
fn incomplete_builder_never_finishes() {
    assert!(Builder::new(Vec::new(), 1, 0).unwrap().finish().is_err());
}

#[test]
fn writer_failure_and_invalid_record_poison_builder() {
    struct Fail {
        remaining: usize,
    }
    impl std::io::Write for Fail {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if self.remaining == 0 {
                return Err(std::io::Error::other("injected"));
            }
            let n = bytes.len().min(self.remaining);
            self.remaining -= n;
            Ok(n)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut builder = Builder::new(Fail { remaining: 20 }, 1, 0).unwrap();
    assert!(builder.message(&message(1)).is_err());
    assert!(builder.finish().is_err());
    let mut builder = Builder::new(Vec::new(), 1, 1).unwrap();
    builder.message(&message(1)).unwrap();
    assert!(builder
        .attachment(&attachment(1, Presence::Included), &mut b"bad".as_slice())
        .is_err());
    assert!(builder.finish().is_err());
}
#[test]
fn original_size_and_inventory_limit_rejected() {
    let mut builder = Builder::new(Vec::new(), 1, 1).unwrap();
    builder.message(&message(1)).unwrap();
    assert!(builder
        .attachment(
            &attachment(1, Presence::Included),
            &mut b"too short".as_slice()
        )
        .is_err());
    assert!(Builder::new(Vec::new(), 100_001, 0).is_err());
}
#[test]
fn hundred_thousand_messages_ten_thousand_manifests_stream() {
    let (reader, writer) = std::os::unix::net::UnixStream::pair().unwrap();
    let result = std::thread::scope(|scope| {
        let producer = scope.spawn(move || {
            let mut builder =
                Builder::new(std::io::BufWriter::new(writer), 100_000, 10_000).unwrap();
            for n in 1..=100_000 {
                builder.message(&message(n)).unwrap();
            }
            for n in 1..=10_000 {
                let mut item = attachment(n, Presence::NotDownloaded);
                item.logical = id((n - 1) / 6 + 1);
                builder.attachment(&item, &mut std::io::empty()).unwrap();
            }
            builder.finish().unwrap();
        });
        let result = archive::validate(std::io::BufReader::new(reader)).unwrap();
        producer.join().unwrap();
        result
    });
    assert_eq!(
        (result.messages, result.attachments, result.missing),
        (100_000, 10_000, 10_000)
    );
}

fn changed_first_manifest(mut data: Vec<u8>, change: impl FnOnce(Vec<u8>) -> Vec<u8>) -> Vec<u8> {
    let attachment_start = 16 + 1 + 16 + 16 + 8 + 4 + "dummy history".len();
    let length_offset = attachment_start + 1 + 16 + 16;
    let old_len =
        u32::from_be_bytes(data[length_offset..length_offset + 4].try_into().unwrap()) as usize;
    let start = length_offset + 4;
    let new = change(data[start..start + old_len].to_vec());
    data.splice(start..start + old_len, new.iter().copied());
    data[length_offset..length_offset + 4].copy_from_slice(&(new.len() as u32).to_be_bytes());
    data
}

#[test]
fn canonical_manifest_retains_all_private_fields_and_optional_preview() {
    let mut item = attachment(1, Presence::Expired);
    item.manifest.file_name = "ダミー画像.png".into();
    item.manifest.mime_type = "image/png".into();
    item.manifest.width = 1024;
    item.manifest.height = 768;
    item.manifest.duration_ms = 250;
    item.manifest.thumbnail = Some(Box::new(chrono_protocol_codec::ThumbnailManifest {
        blob_id: id(3).to_vec(),
        representation_id: id(4).to_vec(),
        content_key: vec![8; 32],
        cipher_sha256: vec![9; 32],
        plaintext_length: 3,
        width: 32,
        height: 32,
        mime_type: "image/png".into(),
    }));
    item.thumbnail_presence = Some(Presence::NotDownloaded);
    let mut builder = Builder::new(Vec::new(), 1, 1).unwrap();
    builder.message(&message(1)).unwrap();
    builder.attachment(&item, &mut std::io::empty()).unwrap();
    let data = builder.finish().unwrap();
    let mut visited = 0;
    archive::validate_with_manifests(
        data.as_slice(),
        &mut |thread, logical, manifest, presence, preview_presence| {
            assert!(
                *thread == item.thread && *logical == item.logical && manifest == &item.manifest
            );
            assert!(
                presence == Presence::Expired && preview_presence == Some(Presence::NotDownloaded)
            );
            visited += 1;
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(visited, 1);
}

#[test]
fn common_manifest_validation_rejects_filename_and_key_shape_on_export_and_import() {
    for mode in [0, 1] {
        let mut item = attachment(1, Presence::Expired);
        if mode == 0 {
            item.manifest.file_name = "../unsafe".into();
        } else {
            item.manifest.content_key.truncate(31);
        }
        let mut builder = Builder::new(Vec::new(), 1, 1).unwrap();
        builder.message(&message(1)).unwrap();
        assert!(builder.attachment(&item, &mut std::io::empty()).is_err());
        assert!(builder.finish().is_err());
        let corrupt = changed_first_manifest(fixture(), |data| {
            let mut manifest = archive::AttachmentManifest::decode(data.as_slice()).unwrap();
            if mode == 0 {
                manifest.file_name = "../unsafe".into();
            } else {
                manifest.content_key.truncate(31);
            }
            manifest.encode_to_vec()
        });
        assert!(archive::validate(corrupt.as_slice()).is_err());
    }
}

#[test]
fn unknown_duplicate_and_nonminimal_protobuf_fields_rejected() {
    for mode in [0, 1, 2] {
        let corrupt = changed_first_manifest(fixture(), |mut data| {
            match mode {
                0 => data.extend([0x70, 1]),
                1 => data.extend([0x58, 1]),
                _ => {
                    assert_eq!(data[1], 16);
                    data.splice(1..2, [0x90, 0]);
                }
            }
            data
        });
        assert!(archive::validate(corrupt.as_slice()).is_err());
    }
}

#[test]
fn seventh_user_attachment_rejected_on_export_and_import() {
    let mut builder = Builder::new(Vec::new(), 1, 7).unwrap();
    builder.message(&message(1)).unwrap();
    for n in 1..=6 {
        builder
            .attachment(&attachment(n, Presence::Expired), &mut std::io::empty())
            .unwrap();
    }
    assert!(builder
        .attachment(&attachment(7, Presence::Expired), &mut std::io::empty())
        .is_err());
    let mut six = Builder::new(Vec::new(), 1, 6).unwrap();
    six.message(&message(1)).unwrap();
    for n in 1..=6 {
        six.attachment(&attachment(n, Presence::Expired), &mut std::io::empty())
            .unwrap();
    }
    let mut encoded = six.finish().unwrap();
    let mut one = Builder::new(Vec::new(), 1, 1).unwrap();
    one.message(&message(1)).unwrap();
    one.attachment(&attachment(7, Presence::Expired), &mut std::io::empty())
        .unwrap();
    let seventh = one.finish().unwrap();
    let start = 16 + 1 + 16 + 16 + 8 + 4 + "dummy history".len();
    encoded[12..16].copy_from_slice(&7u32.to_be_bytes());
    encoded.extend_from_slice(&seventh[start..]);
    assert!(archive::validate(encoded.as_slice()).is_err());
}

#[test]
fn duplicate_representation_blob_or_key_rejected_by_shared_set_validator() {
    for mode in [0, 1, 2] {
        let first = attachment(1, Presence::Expired);
        let mut other = attachment(2, Presence::Expired);
        match mode {
            0 => other.manifest.representation_id = first.manifest.representation_id.clone(),
            1 => other.manifest.blob_id = first.manifest.blob_id.clone(),
            _ => other.manifest.content_key = first.manifest.content_key.clone(),
        }
        let mut builder = Builder::new(Vec::new(), 1, 2).unwrap();
        builder.message(&message(1)).unwrap();
        builder.attachment(&first, &mut std::io::empty()).unwrap();
        assert!(builder.attachment(&other, &mut std::io::empty()).is_err());
    }
}

#[test]
fn original_missing_preview_included_is_reported_without_hiding_original_loss() {
    let mut item = attachment(1, Presence::Expired);
    item.manifest.thumbnail = Some(Box::new(chrono_protocol_codec::ThumbnailManifest {
        blob_id: id(3).to_vec(),
        representation_id: id(4).to_vec(),
        content_key: vec![8; 32],
        cipher_sha256: vec![9; 32],
        plaintext_length: 3,
        width: 32,
        height: 32,
        mime_type: "image/png".into(),
    }));
    item.thumbnail_presence = Some(Presence::Included);
    let mut builder = Builder::new(Vec::new(), 1, 1).unwrap();
    builder.message(&message(1)).unwrap();
    builder
        .attachment_with_preview(&item, &mut std::io::empty(), &mut b"png".as_slice())
        .unwrap();
    let data = builder.finish().unwrap();
    let result = archive::validate(data.as_slice()).unwrap();
    assert_eq!(
        (
            result.included,
            result.missing,
            result.preview_included,
            result.preview_missing,
            result.preview_bytes
        ),
        (0, 1, 1, 0, 3)
    );
    assert!(archive::validate(&data[..data.len() - 1]).is_err());
}

#[test]
fn typed_archive_roundtrip_streams_without_plaintext_disk_and_rejects_final_tamper() {
    use std::io::Write;
    let payload = fixture();
    let total = payload.len() as u64;
    let mut idbytes = [0; 16];
    chrono_protocol_media::random(&mut idbytes).unwrap();
    let directory = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "safetap-archive-encrypted-{}",
        u128::from_be_bytes(idbytes)
    ));
    std::fs::create_dir(&directory).unwrap();
    let cipher_path = directory.join("cipher");
    let (reader, mut writer) = std::os::unix::net::UnixStream::pair().unwrap();
    std::thread::scope(|scope| {
        let producer = scope.spawn(move || {
            writer.write_all(&payload).unwrap();
        });
        chrono_protocol_media::seal(
            reader,
            std::fs::File::create_new(&cipher_path).unwrap(),
            &[7; 32],
            &chrono_protocol_media::Binding([1; 65]),
            chrono_protocol_media::Purpose::Archive,
            total,
        )
        .unwrap();
        producer.join().unwrap();
    });
    for corrupt in [false, true] {
        let mut encrypted = std::fs::read(&cipher_path).unwrap();
        if corrupt {
            *encrypted.last_mut().unwrap() ^= 1;
        }
        let (reader, writer) = std::os::unix::net::UnixStream::pair().unwrap();
        std::thread::scope(|scope| {
            let decrypt = scope.spawn(move || {
                chrono_protocol_media::open(
                    encrypted.as_slice(),
                    writer,
                    &[7; 32],
                    &chrono_protocol_media::Binding([1; 65]),
                    chrono_protocol_media::Purpose::Archive,
                    total,
                )
            });
            let decoded = archive::validate(reader);
            let decrypted = decrypt.join().unwrap();
            if corrupt {
                assert!(decrypted.is_err());
                assert!(decoded.is_err());
            } else {
                assert!(decrypted.is_ok());
                assert_eq!(decoded.unwrap().attachments, 2);
            }
        });
    }
    assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
    std::fs::remove_file(cipher_path).unwrap();
    std::fs::remove_dir(directory).unwrap();
}

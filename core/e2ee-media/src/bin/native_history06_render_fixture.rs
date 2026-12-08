/*
 * chrono-protocol
 * native_history06_render_fixture.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/27.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Public dummy archive for actual recovered legacy UI rendering. No live data.
use prost::Message;
use chrono_protocol_media::{
    archive::Presence,
    history06_archive::{FileReference, Limits},
    history06_export::{self, Source},
    history_export::Layout,
    history_roster_archive::HistoryConversation,
    *,
};
use chrono_protocol_codec::{history::HistoryMessage, history06::*};
use std::{
    io::{Cursor, Read, Write},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::Path,
    sync::atomic::AtomicBool,
};
const OWNER: &str = "11111111111111111111111111111111";
const RED: &[u8] = include_bytes!("../../tests/fixtures/opaque-red-one-pixel.png");
const BLUE: &[u8] = include_bytes!("../../tests/fixtures/opaque-blue-one-pixel.png");
const ARCHIVE: [u8; 16] = [9; 16];
struct Fixture {
    bytes: Cursor<Vec<u8>>,
}
fn representation(role: i32, bytes: Option<&[u8]>, token: u8) -> LegacyRepresentation {
    LegacyRepresentation {
        role,
        included: bytes.map(|data| LegacyIncluded {
            local_reference: vec![token; 16],
            measured_length: data.len() as u64,
            measured_sha256: ciphertext_digest(data).unwrap().to_vec(),
        }),
        missing: bytes.is_none().then_some(LegacyMissing { reason: 1 }),
    }
}
impl Source for Fixture {
    fn conversation(&mut self, _: u32) -> Result<HistoryConversation> {
        Ok(HistoryConversation {
            version: 1,
            thread_id: "123".into(),
            peer_user_id: Some("public-history06-peer".into()),
            connection_id: Some("old:connection".into()),
            display_name: "Public legacy media".into(),
            avatar_asset_reference: None,
            relationship: 1,
            archived_status: 4,
            created_at_utc_micros: Some(1_792_800_000_000_000),
        })
    }
    fn message(&mut self, index: u32) -> Result<History06Message> {
        if index > 3 {
            return Err(Error::Input);
        }
        let mut common = HistoryMessage::default();
        common.version = 1;
        common.thread_id = "123".into();
        common.message_id = format!("legacy-ui-{index}");
        common.sender_state = 1;
        common.sender_user_id = Some(OWNER.into());
        common.body = Some(
            [
                "PUBLIC ORIGINAL",
                "PUBLIC PREVIEW ONLY",
                "PUBLIC BOTH MISSING",
                "PUBLIC UNKNOWN METADATA",
            ][index as usize]
                .into(),
        );
        common.protection = 3;
        common.delivery = 1;
        common.expected_attachment_count = Some(if index == 3 { 3 } else { 1 });
        common.created_at_utc_micros = Some(1_792_800_000_000_000 + i64::from(index) * 1_000_000);
        let descriptors = if index == 3 {
            vec![]
        } else {
            vec![LegacyAttachment {
                original_attachment_id: format!("public-legacy-{index}"),
                file_name: format!("public-{index}.png"),
                mime_type: "image/png".into(),
                declared_length: Some(RED.len() as u64),
                historical_sha256: None,
                width: 1,
                height: 1,
                original: Some(representation(
                    4,
                    (index == 0).then_some(RED),
                    10 + index as u8 * 2,
                )),
                preview: Some(representation(
                    5,
                    (index < 2).then_some(BLUE),
                    11 + index as u8 * 2,
                )),
            }]
        };
        Ok(History06Message {
            schema_version: 6,
            common_history_v1: common.encode_to_vec(),
            archive_local_id: ARCHIVE.to_vec(),
            legacy_attachments: descriptors,
            legacy_origin: 1,
            unresolved_attachment_count: if index == 3 { 3 } else { 0 },
        })
    }
    fn file(&mut self, index: u32) -> Result<(FileReference, Presence)> {
        if index >= 6 {
            return Err(Error::Input);
        }
        let message = index / 2;
        let kind = if index % 2 == 0 { 4 } else { 5 };
        let bytes = if index == 0 {
            Some(RED)
        } else if index == 1 || index == 3 {
            Some(BLUE)
        } else {
            None
        };
        self.bytes = Cursor::new(bytes.unwrap_or_default().to_vec());
        Ok((
            FileReference {
                thread_id: "123".into(),
                message_id: format!("legacy-ui-{message}"),
                kind,
                reference: format!("public-legacy-{message}").into_bytes(),
            },
            if bytes.is_some() {
                Presence::Included
            } else {
                Presence::NotDownloaded
            },
        ))
    }
    fn read_file(&mut self, _: u32, out: &mut [u8]) -> std::io::Result<usize> {
        self.bytes.read(out)
    }
}
fn run(path: &Path) -> std::result::Result<(), Box<dyn std::error::Error>> {
    if !path.is_absolute()
        || !path
            .file_name()
            .is_some_and(|s| s.to_string_lossy().starts_with("safetap-e2ee-history06-"))
        || path.is_symlink()
    {
        return Err("invalid public fixture path".into());
    }
    std::fs::create_dir(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))?;
    let mut source = Fixture {
        bytes: Cursor::new(vec![]),
    };
    let layout = Layout {
        conversations: 1,
        messages: 4,
        files: 6,
    };
    let limits = Limits {
        original_bytes: 64 * 1024 * 1024,
        preview_bytes: 64 * 1024 * 1024,
    };
    let flag = AtomicBool::new(false);
    let plan = history06_export::measure(&mut source, layout, ARCHIVE, limits, OWNER, &flag)
        .map_err(|_| "measure")?;
    let key = archive_key(&[0x55; 32]).map_err(|_| "key")?;
    let mut binding = Binding([0x33; 65]);
    binding.0[0] = 3;
    let cipher = history06_export::seal_snapshot(
        &mut source,
        Vec::new(),
        layout,
        ARCHIVE,
        limits,
        OWNER,
        &plan,
        &key,
        &binding,
        &flag,
    )
    .map_err(|_| "seal")?;
    let digest = ciphertext_digest(cipher.as_slice()).map_err(|_| "digest")?;
    for (name, bytes) in [
        ("history.cipher", cipher.as_slice()),
        ("history.digest", digest.as_slice()),
        (
            "history.length",
            plan.plaintext_length.to_be_bytes().as_slice(),
        ),
    ] {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path.join(name))?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    Ok(())
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 || run(Path::new(&args[1])).is_err() {
        eprintln!("public history06 render fixture failed");
        std::process::exit(1);
    }
    println!("public history06 render fixture ready: conversations=1 messages=4 representations=6");
}

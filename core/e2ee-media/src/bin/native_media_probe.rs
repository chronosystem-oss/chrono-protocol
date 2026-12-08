/*
 * chrono-protocol
 * native_media_probe.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Tiny public dummy fixture only. Plain archive bytes never touch the filesystem.
use chrono_protocol_media::{
    archive, archive_key, ciphertext_digest, open, seal, Binding, Purpose, CHUNK,
};
use std::{io::Write, os::unix::fs::OpenOptionsExt, path::Path};
fn payload(purpose: Purpose) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    if purpose == Purpose::Media {
        return Ok(vec![0x73; CHUNK + 5]);
    }
    let mut builder = archive::Builder::new(Vec::new(), 1, 1).map_err(|_| "archive rejected")?;
    builder
        .message(&archive::Message {
            thread: [1; 16],
            logical: [2; 16],
            utc_micros: 1_792_800_000_000_000,
            body: "dummy-cross-history",
        })
        .map_err(|_| "archive rejected")?;
    builder
        .attachment(
            &archive::Attachment {
                thread: [1; 16],
                logical: [2; 16],
                manifest: archive::AttachmentManifest {
                    blob_id: vec![4; 16],
                    representation_id: vec![3; 16],
                    content_key: vec![0x66; 32],
                    cipher_sha256: vec![0x77; 32],
                    plaintext_length: 5,
                    file_name: "dummy.bin".into(),
                    mime_type: "application/octet-stream".into(),
                    width: 0,
                    height: 0,
                    duration_ms: 0,
                    format_version: 1,
                    thumbnail: None,
                },
                presence: archive::Presence::Included,
                thumbnail_presence: None,
            },
            &mut b"dummy".as_slice(),
        )
        .map_err(|_| "archive rejected")?;
    builder.finish().map_err(|_| "archive rejected".into())
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4
        || !matches!(args[1].as_str(), "emit" | "open")
        || !matches!(args[2].as_str(), "media" | "archive")
    {
        return Err("invalid dummy probe arguments".into());
    }
    let dir = Path::new(&args[3]);
    if !dir.is_absolute()
        || !dir.to_string_lossy().contains("chrono-protocol-media-")
        || dir.is_symlink()
    {
        return Err("refusing non-dummy directory".into());
    }
    let purpose = if args[2] == "media" {
        Purpose::Media
    } else {
        Purpose::Archive
    };
    let mut key = if purpose == Purpose::Media {
        [0x55; 32]
    } else {
        archive_key(&[0x55; 32]).map_err(|_| "KDF rejected")?
    };
    let mut binding = Binding([0x33; 65]);
    binding.0[0] = 1;
    let mut expected = payload(purpose)?;
    if args[1] == "emit" {
        let mut cipher = Vec::new();
        seal(
            expected.as_slice(),
            &mut cipher,
            &key,
            &binding,
            purpose,
            expected.len() as u64,
        )
        .map_err(|_| "seal rejected")?;
        write_new(&dir.join("cipher"), &cipher)?;
        write_new(
            &dir.join("digest"),
            &ciphertext_digest(cipher.as_slice()).map_err(|_| "digest rejected")?,
        )?;
        write_new(&dir.join("length"), &(expected.len() as u64).to_be_bytes())?;
    } else {
        if std::fs::metadata(dir.join("cipher"))?.len() > 2 * CHUNK as u64 {
            return Err("not a tiny dummy fixture".into());
        }
        let cipher = std::fs::read(dir.join("cipher"))?;
        let digest = std::fs::read(dir.join("digest"))?;
        if ciphertext_digest(cipher.as_slice())
            .map_err(|_| "digest rejected")?
            .as_slice()
            != digest
        {
            return Err("digest mismatch".into());
        }
        let total = u64::from_be_bytes(
            std::fs::read(dir.join("length"))?
                .try_into()
                .map_err(|_| "length rejected")?,
        );
        if total != expected.len() as u64 {
            return Err("dummy size mismatch".into());
        }
        let mut plain = Vec::new();
        open(
            cipher.as_slice(),
            &mut plain,
            &key,
            &binding,
            purpose,
            total,
        )
        .map_err(|_| "open rejected")?;
        if plain != expected {
            return Err("dummy payload mismatch".into());
        }
        if purpose == Purpose::Archive {
            archive::validate(plain.as_slice()).map_err(|_| "schema rejected")?;
        }
        let mut reply = Vec::new();
        seal(plain.as_slice(), &mut reply, &key, &binding, purpose, total)
            .map_err(|_| "reply rejected")?;
        write_new(&dir.join("reply-cipher"), &reply)?;
        write_new(
            &dir.join("reply-digest"),
            &ciphertext_digest(reply.as_slice()).map_err(|_| "digest rejected")?,
        )?;
        plain.fill(0);
    }
    // Public fixed fixture keys/data only; no user keys or plaintext are logged.
    expected.fill(0);
    key.fill(0);
    println!("native media/archive probe passed");
    Ok(())
}
fn main() {
    if run().is_err() {
        eprintln!("native media/archive probe failed");
        std::process::exit(1);
    }
}

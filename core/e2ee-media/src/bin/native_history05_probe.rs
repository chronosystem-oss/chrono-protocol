/*
 * chrono-protocol
 * native_history05_probe.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Tiny public dummy only. STHIST04 decoding is in RAM, never a plaintext file.
#[allow(dead_code)]
#[path = "../../tests/support/history_fixture.rs"]
mod fixture04;
use chrono_protocol_media::{
    archive::Presence,
    history_archive::{self, FileReference, HistoryMessage},
    history_roster_archive::{Builder, HistoryConversation},
    *,
};
use std::{
    io::Write,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::Path,
};
#[derive(Default)]
struct Collector {
    messages: Vec<HistoryMessage>,
    files: Vec<(FileReference, Presence, Vec<u8>)>,
}
impl history_archive::HistorySink for Collector {
    fn message(&mut self, value: &HistoryMessage) -> Result<()> {
        self.messages.push(value.clone());
        Ok(())
    }
    fn file_begin(&mut self, reference: &FileReference, presence: Presence, _: u64) -> Result<()> {
        self.files.push((reference.clone(), presence, Vec::new()));
        Ok(())
    }
    fn file_chunk(&mut self, bytes: &[u8]) -> Result<()> {
        let file = self.files.last_mut().ok_or(Error::Input)?;
        if file.2.len() + bytes.len() > 1_048_576 {
            return Err(Error::Input);
        }
        file.2.extend_from_slice(bytes);
        Ok(())
    }
    fn file_end(&mut self) -> Result<()> {
        Ok(())
    }
}
fn run(dir: &Path) -> std::result::Result<(), Box<dyn std::error::Error>> {
    if !dir.is_absolute()
        || !dir.to_string_lossy().contains("safetap-e2ee-history05-")
        || dir.is_symlink()
    {
        return Err("invalid fixture directory".into());
    }
    let source = dir.join("safetap-e2ee-history04-source");
    std::fs::create_dir(&source)?;
    std::fs::set_permissions(&source, std::fs::Permissions::from_mode(0o700))?;
    fixture04::write_with_images(
        &source,
        include_bytes!("../../tests/fixtures/opaque-red-one-pixel.png"),
        include_bytes!("../../tests/fixtures/opaque-blue-one-pixel.png"),
    )?;
    let cipher = std::fs::read(source.join("history.cipher"))?;
    let total = u64::from_be_bytes(
        std::fs::read(source.join("history.length"))?
            .try_into()
            .map_err(|_| "invalid fixture size")?,
    );
    let key = archive_key(&[0x55; 32]).map_err(|_| "fixture key")?;
    let mut binding = Binding([0x33; 65]);
    binding.0[0] = 3;
    let mut plain = Vec::new();
    open(
        cipher.as_slice(),
        &mut plain,
        &key,
        &binding,
        Purpose::Archive,
        total,
    )
    .map_err(|_| "fixture open")?;
    let mut collected = Collector::default();
    history_archive::parse_into(
        plain.as_slice(),
        &mut collected,
        "11111111111111111111111111111111",
    )
    .map_err(|_| "fixture parse")?;
    plain.fill(0);
    std::fs::remove_dir_all(source)?;
    let mut builder = Builder::new(
        Vec::new(),
        2,
        collected.messages.len() as u32,
        collected.files.len() as u32,
    )
    .map_err(|_| "fixture builder")?;
    for (thread, name, status, connection, relation) in [
        ("123", "Restored public dummy", 1, Some("old:connection"), 1),
        ("old:empty", "Archived empty thread", 2, None, 3),
    ] {
        builder
            .conversation(&HistoryConversation {
                version: 1,
                thread_id: thread.into(),
                peer_user_id: Some("history-fixture-peer".into()),
                connection_id: connection.map(String::from),
                display_name: name.into(),
                avatar_asset_reference: Some("asset:dummy-v2".into()),
                relationship: relation,
                archived_status: status,
                created_at_utc_micros: Some(1_792_800_000_123_456),
            })
            .map_err(|_| "fixture roster")?;
    }
    for message in &collected.messages {
        builder.message(message).map_err(|_| "fixture message")?;
    }
    for (reference, presence, bytes) in &collected.files {
        builder
            .file(reference, *presence, &mut bytes.as_slice())
            .map_err(|_| "fixture file")?;
    }
    let mut plain = builder.finish().map_err(|_| "fixture finish")?;
    let total = plain.len() as u64;
    let mut cipher = Vec::new();
    seal(
        plain.as_slice(),
        &mut cipher,
        &key,
        &binding,
        Purpose::Archive,
        total,
    )
    .map_err(|_| "fixture seal")?;
    plain.fill(0);
    let digest = ciphertext_digest(cipher.as_slice()).map_err(|_| "fixture digest")?;
    for (name, bytes) in [
        ("history.cipher", cipher.as_slice()),
        ("history.digest", digest.as_slice()),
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
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 || run(Path::new(&args[1])).is_err() {
        eprintln!("public archive05 fixture failed");
        std::process::exit(1);
    }
    println!("public archive05 fixture ready");
}

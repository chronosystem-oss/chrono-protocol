/*
 * chrono-protocol
 * mobile_interop.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/28.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Disposable public-fixture interoperability probe, not application key custody.
use chrono_protocol_media::{transform_file_verified, Binding, Error, Purpose, CHUNK};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

fn save(path: &Path, bytes: &[u8]) {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .expect("fresh dummy output required");
    file.write_all(bytes).unwrap();
    file.sync_all().unwrap();
}
pub fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert!(args.len() == 3, "usage: mobile_interop seal|open DUMMY_DIR");
    let dir = Path::new(&args[2]);
    assert!(dir.is_absolute() && dir.is_dir());
    let body: Vec<_> = (0..CHUNK + 17).map(|i| (i % 251) as u8).collect();
    let key = [7; 32]; // PUBLIC DUMMY KEY: never replace this with user material.
    let binding = Binding([1; 65]);
    for (name, purpose) in [("media", Purpose::Media), ("archive", Purpose::Archive)] {
        let cipher = dir.join(format!("{name}.cipher"));
        let digest_path = dir.join(format!("{name}.digest"));
        match args[1].as_str() {
            "seal" => {
                let plain = dir.join(format!("{name}.dummy"));
                save(&plain, &body);
                let digest = transform_file_verified(
                    &plain,
                    &cipher,
                    &key,
                    &binding,
                    purpose,
                    body.len() as u64,
                    false,
                    None,
                )
                .unwrap();
                save(&digest_path, &digest);
            }
            "open" => {
                let digest: [u8; 32] = fs::read(digest_path).unwrap().try_into().unwrap();
                let plain = dir.join(format!("{name}.opened"));
                transform_file_verified(
                    &cipher,
                    &plain,
                    &key,
                    &binding,
                    purpose,
                    body.len() as u64,
                    true,
                    Some(&digest),
                )
                .unwrap();
                assert!(fs::read(&plain).unwrap() == body);
                for mutation in ["binding", "digest", "ciphertext"] {
                    let mut changed_binding = Binding([1; 65]);
                    let mut changed_digest = digest;
                    let mut input = cipher.clone();
                    match mutation {
                        "binding" => changed_binding.0[1] ^= 1,
                        "digest" => changed_digest[0] ^= 1,
                        _ => {
                            let mut bytes = fs::read(&cipher).unwrap();
                            let last = bytes.len() - 1;
                            bytes[last] ^= 1;
                            input = dir.join(format!("{name}.altered"));
                            save(&input, &bytes);
                        }
                    }
                    let refused = dir.join(format!("{name}.refused-{mutation}"));
                    let result = transform_file_verified(
                        &input,
                        &refused,
                        &key,
                        &changed_binding,
                        purpose,
                        body.len() as u64,
                        true,
                        Some(&changed_digest),
                    );
                    assert!(
                        result == Err(Error::Rejected),
                        "altered fixture must be rejected"
                    );
                    assert!(
                        !refused.exists(),
                        "rejected plaintext must not be published"
                    );
                }
            }
            _ => panic!("unknown fixture phase"),
        }
    }
    println!("chrono-protocol media interop {}: passed", args[1]);
}

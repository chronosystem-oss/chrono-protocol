#!/usr/bin/env python3
#
# chrono-protocol
# prepare_source_offer.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Prepare private complete source/offline dependencies and preserved license terms."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import uuid
from runtime_notices import copy_distribution_notices
from export_public_source import public_inputs

MPL_SHA256 = "3f3d9e0024b1921b067d6f7f88deb4a60cbe7a78e76c64e3f1d7fc3b779b9d04"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--notices", type=Path, required=True)
    parser.add_argument("--mpl-text", type=Path, required=True, help="official Mozilla MPL2.0 plaintext")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    if hashlib.sha256(args.mpl_text.read_bytes()).hexdigest() != MPL_SHA256:
        raise ValueError("MPL reference text differs from reviewed official version")
    output = root / ".cache/source-offers" / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    source = output / "src"; source.mkdir()
    original = {}
    for name, data in sorted(public_inputs(root).items()):
        target = source / name; target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        original[name] = hashlib.sha256(data).hexdigest()
    vendor = output / "vendor"
    command = ["cargo", "vendor", "--frozen", "--versioned-dirs", "--manifest-path", str(source / "core/e2ee-mls/Cargo.toml")]
    for component in ("e2ee-protocol", "e2ee-media", "e2ee-ratchet-contract"):
        command += ["--sync", str(source / "core" / component / "Cargo.toml")]
    command.append(str(vendor))
    run = subprocess.run(command, cwd=source, text=True, capture_output=True)
    (output / "vendor.log").write_text(run.stderr)
    run.check_returncode()
    config = source / ".cargo/config.toml"; config.parent.mkdir()
    config.write_text(run.stdout.replace(str(vendor), "../vendor"))
    cargo_home = output / "empty-cargo-home"; cargo_home.mkdir(mode=0o700)
    offline_env = dict(os.environ, CARGO_HOME=str(cargo_home), CARGO_NET_OFFLINE="true")
    resolved = {}
    for component in ("e2ee-protocol", "e2ee-media", "e2ee-ratchet-contract", "e2ee-mls"):
        run = subprocess.run(["cargo", "metadata", "--frozen", "--format-version", "1", "--manifest-path",
                             str(source / "core" / component / "Cargo.toml")], cwd=source, env=offline_env, text=True, capture_output=True)
        (output / (component + "-offline.log")).write_text(run.stderr)
        run.check_returncode()
        metadata = json.loads(run.stdout)
        for package in metadata["packages"]:
            manifest = Path(package["manifest_path"]).resolve(strict=True)
            if not manifest.is_relative_to(output):
                raise ValueError("offline package escaped the complete source offer")
        resolved[component] = len(metadata["packages"])
    notices = output / "notices"
    notice_proof = copy_distribution_notices(root, args.notices, notices)
    sodium = root / ".cache/libsodium/libsodium-1.0.22.tar.gz"
    if hashlib.sha256(sodium.read_bytes()).hexdigest() != "adbdd8f16149e81ac6078a03aca6fc03b592b89ef7b5ed83841c086191be3349":
        raise ValueError("sodium source archive mismatch")
    shutil.copyfile(sodium, output / sodium.name)
    shutil.copyfile(Path(str(sodium) + ".minisig"), output / (sodium.name + ".minisig"))
    (output / "SOURCE-OFFER.md").write_text(
        "Private, unpublished candidate source offer. Own code MIT; all upstream terms preserved.\n"
        "Exact source and Cargo-frozen offline dependencies are included, with sodium signed source.\n"
        "hpke-rs-family terms remain MPL2.0 as declared; upstream root Apache/MIT files do not replace them.\n"
        "The official MPL2.0 body is supplied separately, unchanged. No upstream license is rewritten.\n"
        "Recipients must receive this source/notices with the matching binary candidate if distribution is approved.\n"
        "Source availability/notice preparation is not an independent legal or cryptographic audit.\n"
        "Offline Cargo resolution was verified for all four component workspaces. Native sodium/toolchain setup\n"
        "and actual compilation still follow README and pinned build receipts; metadata is not a fresh build.\n")
    files = {str(p.relative_to(output)): hashlib.sha256(p.read_bytes()).hexdigest()
             for p in sorted(output.rglob("*")) if p.is_file() and p.suffix != ".log"}
    (output / "receipt.json").write_text(json.dumps({
        "sourceInputs": original, "files": files, "offlineWorkspaces": 4, "emptyCargoHome": True, "offlineResolvedPackages": resolved,
        "vendorDirectories": len([p for p in vendor.iterdir() if p.is_dir()]),
        "distributionNotices": notice_proof,
        "mplReference": {"url": "https://www.mozilla.org/media/MPL/2.0/index.txt", "sha256": MPL_SHA256},
        "published": False, "upstreamTermsPreserved": True, "outboundLicense": "MIT (own code only)",
    }, indent=2) + "\n")
    print("source offer: " + str(output))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
#
# chrono-protocol
# test_mobile_interop.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Exchange public dummy MLS/media fixtures between dedicated virtual devices."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import uuid


def require(condition, message):
    # Acceptance checks must still run under python -O.
    if not condition:
        raise ValueError(message)


def check_phase_result(text, component, phase):
    expected = f"chrono-protocol {'MLS' if component == 'mls' else component} interop {phase}: passed"
    require(text.strip() == expected, "one explicit successful fixture phase required")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--simulator", required=True)
    parser.add_argument("--emulator", required=True)
    parser.add_argument("--ios-receipt", type=Path, required=True)
    parser.add_argument("--android-receipt", type=Path, required=True)
    args = parser.parse_args()
    uuid.UUID(args.simulator)
    if not re.fullmatch(r"emulator-[0-9]+", args.emulator):
        raise SystemExit("physical Android devices are excluded")
    adb = os.environ.get("ADB", "adb")
    adb_cmd = [adb, "-s", args.emulator]
    devices = json.loads(subprocess.check_output(["xcrun", "simctl", "list", "devices", "--json"]))
    names = [d["name"] for group in devices["devices"].values() for d in group if d["udid"] == args.simulator]
    if len(names) != 1 or not names[0].startswith("chrono-protocol-native-"):
        raise ValueError("dedicated chrono simulator required")
    name = subprocess.check_output(adb_cmd + ["emu", "avd", "name"], text=True)
    if not name.splitlines()[0].startswith("Chrono_Protocol_Native_"):
        raise ValueError("dedicated Chrono AVD required")
    binaries = {}
    hashes = {}
    for platform, receipt, target in [("ios", args.ios_receipt, "aarch64-apple-ios-sim"),
                                       ("android", args.android_receipt, "aarch64-linux-android")]:
        record = json.loads(receipt.read_text())
        require(record["target"] == target and len(record["probes"]) == 2, "wrong target or probe count")
        for probe in record["probes"]:
            path = Path(probe["executable"])
            require(hashlib.sha256(path.read_bytes()).hexdigest() == probe["sha256"], "probe hash mismatch")
            key = (platform, probe["component"])
            require(key not in binaries, "duplicate probe")
            binaries[key] = path
            hashes[key] = probe["sha256"]
    require(set(binaries) == {(p, c) for p in ("ios", "android") for c in ("mls", "media")}, "incomplete probe matrix")
    root = Path(__file__).resolve().parents[1]
    run_id = uuid.uuid4().hex
    output = root / ".cache/mobile-interop" / run_id
    output.mkdir(parents=True, mode=0o700)
    remote = "/data/local/tmp/chrono-protocol-interop-" + run_id
    subprocess.run(adb_cmd + ["shell", "mkdir", "-m", "700", remote], check=True)
    for component in ("mls", "media"):
        subprocess.run(adb_cmd + ["push", str(binaries["android", component]), remote + "/" + component],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        subprocess.run(adb_cmd + ["shell", "chmod", "700", remote + "/" + component], check=True)
    phases = []

    def run(platform, component, phase, directory):
        if platform == "ios":
            command = ["xcrun", "simctl", "spawn", args.simulator,
                       str(binaries[platform, component]), phase, str(directory)]
        else:
            command = adb_cmd + ["shell", remote + "/" + component, phase, str(directory)]
        result = subprocess.run(command, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
        log = output / (str(len(phases)) + "-" + platform + "-" + component + "-" + phase + ".log")
        log.write_text(result.stdout)
        result.check_returncode()
        check_phase_result(result.stdout, component, phase)
        phases.append({"platform": platform, "component": component, "phase": phase,
                       "rawLogSHA256": hashlib.sha256(log.read_bytes()).hexdigest()})
        print(f"{platform} {component} {phase}: passed", flush=True)

    def transfer(direction, names, local, android):
        for name in names:
            # The allowlist excludes all private snapshot and plaintext files.
            require(name in ("offer.json", "dispatch.json", "reply.json", "media.cipher",
                            "media.digest", "archive.cipher", "archive.digest"), "fixture transfer not allowed")
            if direction == "push":
                command = adb_cmd + ["push", str(local / name), android + "/" + name]
            else:
                command = adb_cmd + ["pull", android + "/" + name, str(local / name)]
            subprocess.run(command, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    for sender in ("ios", "android"):
        local = output / (sender + "-sender")
        local.mkdir(mode=0o700)
        android = remote + "/" + sender + "-sender"
        subprocess.run(adb_cmd + ["shell", "mkdir", "-m", "700", android], check=True)
        recipient = "android" if sender == "ios" else "ios"
        directories = {"ios": local, "android": android}
        run(recipient, "mls", "offer", directories[recipient])
        transfer("pull" if sender == "ios" else "push", ["offer.json"], local, android)
        run(sender, "mls", "send", directories[sender])
        transfer("push" if sender == "ios" else "pull", ["dispatch.json"], local, android)
        run(recipient, "mls", "reply", directories[recipient])
        transfer("pull" if sender == "ios" else "push", ["reply.json"], local, android)
        run(sender, "mls", "finish", directories[sender])
        run(sender, "media", "seal", directories[sender])
        transfer("push" if sender == "ios" else "pull",
                 ["media.cipher", "media.digest", "archive.cipher", "archive.digest"], local, android)
        run(recipient, "media", "open", directories[recipient])
    for key, path in binaries.items():
        # Paths still match the immutable build receipts after execution.
        require(hashlib.sha256(path.read_bytes()).hexdigest() == hashes[key], "probe changed during execution")
    subprocess.run(adb_cmd + ["shell", "rm", "-r", remote], check=True)
    (output / "receipt.json").write_text(json.dumps({
        "executedAtUTC": datetime.now(timezone.utc).isoformat(), "phases": phases,
        "mlsDirections": 2, "mediaAndArchiveDirections": 2,
        "physicalDeviceUsed": False,
        "privateSnapshotsTransferred": False,
        "sourceReceiptsSHA256": [hashlib.sha256(p.read_bytes()).hexdigest()
                                 for p in (args.ios_receipt, args.android_receipt)],
        "scope": "Native dummy interoperation, not server identity admission or app/OS integration",
    }, indent=2) + "\n")
    print("receipt: " + str(output / "receipt.json"))


if __name__ == "__main__":
    main()

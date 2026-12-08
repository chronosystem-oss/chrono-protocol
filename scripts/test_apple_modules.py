#!/usr/bin/env python3
#
# chrono-protocol
# test_apple_modules.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Import assembled XCFramework C modules from Swift; run only the simulator."""
import argparse
import hashlib
import json
from pathlib import Path
import plistlib
import subprocess
import uuid


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--simulator", required=True)
    args = parser.parse_args()
    uuid.UUID(args.simulator)
    root = Path(__file__).resolve().parents[1]
    candidate = args.candidate.resolve(strict=True)
    receipt = json.loads((candidate / "receipt.json").read_text())
    for name, digest in receipt["files"].items():
        path = candidate / name
        if path.is_symlink() or not path.resolve().is_relative_to(candidate):
            raise ValueError("unsafe candidate manifest path")
        if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            raise ValueError("candidate input hash mismatch")
    devices = json.loads(subprocess.check_output(["xcrun", "simctl", "list", "devices", "--json"]))
    matches = [d for group in devices["devices"].values() for d in group if d["udid"] == args.simulator]
    if len(matches) != 1 or not matches[0]["name"].startswith("chrono-protocol-native-"):
        raise ValueError("dedicated chrono simulator required")
    output = root / ".cache/apple-module-tests" / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    source = root / "tests/apple_module_smoke.swift"
    results = []
    for variant, sdk_name, target in [("device", "iphoneos", "arm64-apple-ios17.0"),
                                       ("simulator", "iphonesimulator", "arm64-apple-ios17.0-simulator")]:
        flags = []
        libraries = []
        for module in ("ChronoMLS", "ChronoMedia"):
            framework = candidate / (module + ".xcframework")
            info = plistlib.loads((framework / "Info.plist").read_bytes())
            slices = [v for v in info["AvailableLibraries"] if v.get("SupportedPlatformVariant", "device") == variant]
            if len(slices) != 1:
                raise ValueError("one exact framework slice required")
            value = slices[0]
            base = framework / value["LibraryIdentifier"]
            flags += ["-I", str(base / value["HeadersPath"] / module)]
            libraries.append(str(base / value["LibraryPath"]))
        sdk = subprocess.check_output(["xcrun", "--sdk", sdk_name, "--show-sdk-path"], text=True).strip()
        command = ["xcrun", "swiftc", "-swift-version", "6", "-warnings-as-errors", "-O", "-target", target,
                   "-sdk", sdk] + flags + [str(source)] + libraries + ["-framework", "Security", "-framework", "CoreFoundation", "-liconv", "-lresolv"]
        executable = output / ("swift-" + variant)
        built = subprocess.run(command + ["-o", str(executable)], text=True,
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (output / (variant + "-build.log")).write_text(built.stdout)
        built.check_returncode()
        record = {"variant": variant, "compiled": True, "executed": False,
                  "executableSHA256": hashlib.sha256(executable.read_bytes()).hexdigest(),
                  "buildLogSHA256": hashlib.sha256(built.stdout.encode()).hexdigest()}
        if variant == "simulator":
            run = subprocess.run(["xcrun", "simctl", "spawn", args.simulator, str(executable)], text=True,
                                 stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=60)
            (output / "simulator-run.log").write_text(run.stdout)
            run.check_returncode()
            if run.stdout.strip() != "chrono-protocol Swift modules: passed":
                raise ValueError("one successful Swift module probe required")
            record.update(executed=True, runLogSHA256=hashlib.sha256(run.stdout.encode()).hexdigest())
        results.append(record)
        print(variant + ": compiled" + (" and executed" if record["executed"] else "; not executed"), flush=True)
    (output / "receipt.json").write_text(json.dumps({
        "candidateReceiptSHA256": hashlib.sha256((candidate / "receipt.json").read_bytes()).hexdigest(),
        "probeSourceSHA256": hashlib.sha256(source.read_bytes()).hexdigest(),
        "results": results, "physicalDeviceUsed": False,
        "scope": "Swift module/ABI smoke; no app, UI, storage or keychain acceptance",
    }, indent=2) + "\n")
    print("receipt: " + str(output / "receipt.json"))


if __name__ == "__main__":
    main()

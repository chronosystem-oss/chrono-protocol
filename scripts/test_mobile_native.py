#!/usr/bin/env python3
#
# chrono-protocol
# test_mobile_native.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Execute exact native suites on an explicitly selected disposable simulator."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import uuid

EXPECTED = {"product_protocol": 10, "history06_contract": 14,
            "history_ffi_contract": 4, "cancel_contract": 5}


def check_result(text, count):
    results = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;", text, re.M)
    if results != [(str(count), "0", "0", "0", "0")]:
        raise ValueError("expected exactly one complete suite, no failures/ignores/filters")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=("ios-sim", "android"))
    parser.add_argument("--device", required=True, help="explicit dedicated simulator UUID or emulator serial")
    parser.add_argument("--artifacts", type=Path, action="append", required=True, help="cargo --no-run --message-format=json output")
    parser.add_argument("--suite", action="append", choices=tuple(EXPECTED), help="explicit affected suite subset; omitted means all")
    args = parser.parse_args()
    expected = {name: EXPECTED[name] for name in (args.suite or EXPECTED)}
    if args.suite and len(args.suite) != len(set(args.suite)):
        raise ValueError("duplicate suite selection")
    if args.platform == "ios-sim":
        uuid.UUID(args.device)
    elif not re.fullmatch(r"emulator-[0-9]+", args.device):
        raise SystemExit("physical Android devices are excluded")
    root = Path(__file__).resolve().parents[1]
    run_id = uuid.uuid4().hex
    output = root / ".cache/mobile-runs" / run_id
    output.mkdir(parents=True, mode=0o700)
    results = []
    binaries = {}
    for source in args.artifacts:
        for line in source.read_text().splitlines():
            value = json.loads(line)
            name = value.get("target", {}).get("name")
            if (value.get("reason") == "compiler-artifact" and name in expected
                    and value["target"].get("kind") == ["test"] and value.get("executable")):
                if name in binaries:
                    raise ValueError("duplicate suite artifact")
                binaries[name] = Path(value["executable"]).resolve()
    if set(binaries) != set(expected):
        raise ValueError("the four exact suites are required")
    env = os.environ.copy()
    if args.platform == "ios-sim":
        # No application sandbox, Keychain, Files or Push claims follow from spawn.
        devices = json.loads(subprocess.check_output(["xcrun", "simctl", "list", "devices", "--json"], env=env))
        matches = [d for group in devices["devices"].values() for d in group if d["udid"] == args.device]
        if len(matches) != 1 or not matches[0]["name"].startswith("chrono-protocol-native-"):
            raise ValueError("use a dedicated chrono-protocol-native-* simulator")
        env["SIMCTL_CHILD_TMPDIR"] = str(output)
    else:
        adb = env.get("ADB", "adb")
        remote = "/data/local/tmp/chrono-protocol-" + run_id
        name = subprocess.check_output([adb, "-s", args.device, "emu", "avd", "name"], text=True)
        if not name.splitlines() or not name.splitlines()[0].startswith("Chrono_Protocol_Native_"):
            raise ValueError("use a dedicated Chrono_Protocol_Native_* AVD")
        subprocess.run([adb, "-s", args.device, "shell", "mkdir", "-m", "700", remote], check=True)
    for suite, executable in sorted(binaries.items()):
        digest = hashlib.sha256(executable.read_bytes()).hexdigest()
        if args.platform == "ios-sim":
            command = ["xcrun", "simctl", "spawn", args.device, str(executable), "--test-threads=1"]
        else:
            target = remote + "/" + suite
            subprocess.run([adb, "-s", args.device, "push", str(executable), target], check=True, stdout=subprocess.DEVNULL)
            subprocess.run([adb, "-s", args.device, "shell", "chmod", "700", target], check=True)
            command = [adb, "-s", args.device, "shell", "env", "TMPDIR=" + remote, target, "--test-threads=1"]
        run = subprocess.run(command, env=env, text=True, stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT, timeout=180)
        log = output / (suite + ".log")
        log.write_text(run.stdout)
        run.check_returncode()
        check_result(run.stdout, expected[suite])
        if hashlib.sha256(executable.read_bytes()).hexdigest() != digest:
            raise ValueError("binary changed during execution")
        results.append({"suite": suite, "passed": expected[suite], "failed": 0,
                        "ignored": 0, "executableSHA256": digest,
                        "rawLogSHA256": hashlib.sha256(log.read_bytes()).hexdigest()})
        print(suite + ": passed " + str(expected[suite]), flush=True)
    if args.platform == "android":
        # Only this UUID's newly created dummy namespace, never an app directory.
        subprocess.run([adb, "-s", args.device, "shell", "rm", "-r", remote], check=True)
    (output / "receipt.json").write_text(json.dumps({
        "executedAtUTC": datetime.now(timezone.utc).isoformat(), "platform": args.platform, "profile": "release",
        "scope": "Native suite execution; not app/bindings/OS integration acceptance",
        "selectedSuites": list(expected), "fullMatrix": set(expected) == set(EXPECTED),
        "results": results, "physicalDeviceUsed": False,
    }, indent=2) + "\n")
    print("receipt: " + str(output / "receipt.json"))


if __name__ == "__main__":
    main()

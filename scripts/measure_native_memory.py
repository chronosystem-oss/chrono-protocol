#!/usr/bin/env python3
#
# chrono-protocol
# measure_native_memory.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Run two isolated public-fixture memory diagnostics; no production budget claim."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import uuid

CASES = [
    ("history_roster_contract", "hundred_thousand_messages_and_thousand_rosters_stream_without_full_body_snapshot"),
    ("stream_contract", "large_archive_uses_bounded_io_and_temp_file_not_total_memory"),
]


def parse_rss(text, system):
    outcomes = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;", text, re.M)
    if outcomes != [("1", "0", "0")]:
        raise ValueError("exact one passed case with zero failure/ignore required")
    if system == "Darwin":
        values = re.findall(r"^\s*(\d+)\s+maximum resident set size\s*$", text, re.M)
        factor = 1
    elif system == "Linux":
        values = re.findall(r"^\s*Maximum resident set size \(kbytes\):\s*(\d+)\s*$", text, re.M)
        factor = 1024
    else:
        raise ValueError("unsupported OS accounting units")
    if len(values) != 1 or int(values[0]) <= 0:
        raise ValueError("one positive maximum RSS value required")
    return int(values[0]) * factor


def main():
    root = Path(__file__).resolve().parents[1]
    system = platform.system()
    if system not in ("Darwin", "Linux"):
        raise SystemExit("only Darwin/Linux process accounting is supported")
    if not os.environ.get("SAFETAP_SODIUM_LIB_DIR"):
        raise SystemExit("set SAFETAP_SODIUM_LIB_DIR to the verified static library")
    output = root / ".cache/measurements" / str(uuid.uuid4())
    output.mkdir(parents=True, mode=0o700)
    env = os.environ.copy()
    env["LC_ALL"] = "C"
    env.setdefault("CARGO_TARGET_DIR", str(root / ".cache/target"))
    results = []
    for target, case in CASES:
        command = ["cargo", "test", "--locked", "--no-run", "--message-format=json",
                   "--manifest-path", str(root / "core/e2ee-media/Cargo.toml"), "--test", target]
        build = subprocess.run(command, cwd=root, env=env, text=True, capture_output=True)
        (output / (target + "-build.log")).write_text(build.stderr)
        build.check_returncode()
        artifacts = [json.loads(line) for line in build.stdout.splitlines() if line.startswith("{")]
        matches = [value for value in artifacts if value.get("reason") == "compiler-artifact"
                   and value.get("target", {}).get("name") == target
                   and value.get("target", {}).get("kind") == ["test"] and value.get("executable")]
        if len(matches) != 1:
            raise RuntimeError("one exact integration-test executable required")
        executable = Path(matches[0]["executable"])
        digest = hashlib.sha256(executable.read_bytes()).hexdigest()
        arguments = ["/usr/bin/time", "-l" if system == "Darwin" else "-v", str(executable), "--exact", case]
        run = subprocess.run(arguments, cwd=root, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (output / (target + "-run.log")).write_text(run.stdout)
        run.check_returncode()
        rss = parse_rss(run.stdout, system)
        if hashlib.sha256(executable.read_bytes()).hexdigest() != digest:
            raise RuntimeError("test binary changed during measurement")
        results.append({"target": target, "case": case, "actualCases": 1,
                        "maximumRSSBytes": rss, "executableSHA256": digest})
    report = {"host": system, "arch": platform.machine(), "profile": "debug", "results": results,
              "applicationMemoryIssueResolved": False, "productionBudgetAccepted": False}
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()

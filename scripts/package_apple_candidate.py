#!/usr/bin/env python3
#
# chrono-protocol
# package_apple_candidate.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Assemble private two-slice XCFramework candidates; never publish or sign."""
import argparse
import hashlib
import json
from pathlib import Path
import plistlib
import shutil
import subprocess
import uuid
from runtime_notices import copy_distribution_notices


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--device-libraries", type=Path, required=True)
    parser.add_argument("--simulator-libraries", type=Path, required=True)
    parser.add_argument("--notices", type=Path, required=True, help="collector inventory.json")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    inventory = json.loads(args.notices.read_text())
    if inventory["missingThirdPartyNoticeFiles"] or inventory["upstreamRetrievalFailures"]:
        raise ValueError("resolve missing notice collection before assembling the review candidate")
    output = root / ".cache/apple-candidates" / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    frameworks = []
    for module, library, header in [
        ("ChronoMLS", "chrono_protocol_mls_ffi", root / "core/e2ee-mls/ffi/include/safetap_mls.h"),
        ("ChronoMedia", "chrono_protocol_media", root / "core/e2ee-media/include/safetap_e2ee_media.h"),
    ]:
        headers = output / "header-inputs" / module
        module_headers = headers / module
        module_headers.mkdir(parents=True)
        shutil.copyfile(header, module_headers / header.name)
        (module_headers / "module.modulemap").write_text(f'module {module} {{\n  header "{header.name}"\n  export *\n}}\n')
        framework = output / (module + ".xcframework")
        device = args.device_libraries.resolve(strict=True) / ("lib" + library + ".a")
        simulator = args.simulator_libraries.resolve(strict=True) / device.name
        command = ["xcodebuild", "-create-xcframework", "-library", str(device), "-headers", str(headers),
                   "-library", str(simulator), "-headers", str(headers), "-output", str(framework)]
        with (output / (module + "-assembly.log")).open("xb") as log:
            subprocess.run(command, stdout=log, stderr=subprocess.STDOUT, check=True)
        info = plistlib.loads((framework / "Info.plist").read_bytes())
        available = info["AvailableLibraries"]
        actual = {(v["SupportedPlatform"], v.get("SupportedPlatformVariant", "device"), tuple(v["SupportedArchitectures"])) for v in available}
        if actual != {("ios", "device", ("arm64",)), ("ios", "simulator", ("arm64",))}:
            raise ValueError("unexpected XCFramework slice matrix")
        for value in available:
            source = simulator if value.get("SupportedPlatformVariant") == "simulator" else device
            copy = framework / value["LibraryIdentifier"] / value["LibraryPath"]
            if hashlib.sha256(copy.read_bytes()).digest() != hashlib.sha256(source.read_bytes()).digest():
                raise ValueError("assembled library differs from accepted input")
        frameworks.append({"module": module, "slices": available,
                           "deviceLibrarySHA256": hashlib.sha256(device.read_bytes()).hexdigest(),
                           "simulatorLibrarySHA256": hashlib.sha256(simulator.read_bytes()).hexdigest(),
                           "headerSHA256": hashlib.sha256(header.read_bytes()).hexdigest()})
    notices = output / "notices"
    notice_proof = copy_distribution_notices(root, args.notices, notices)
    for name in ("LICENSE", "LICENSE-SCOPE.md", "THIRD-PARTY.md", "SECURITY.md"):
        shutil.copyfile(root / name, output / name)
    (output / "CANDIDATE.md").write_text("Private unsigned acceptance candidate. NOT approved for redistribution or production.\n"
        "Own code is MIT; notice applicability review remains pending. Independent external audit not performed; optional, not a release prerequisite.\n"
        "arm64 iOS17 build floor, arm64 simulator; no x86 simulator or minimum-OS runtime claim.\n")
    (output / "receipt.json").write_text(json.dumps({
        "frameworks": frameworks, "noticeInventorySHA256": hashlib.sha256(args.notices.read_bytes()).hexdigest(),
        "distributionNotices": notice_proof,
        "published": False, "signed": False, "legalApproval": False,
        "files": {str(p.relative_to(output)): hashlib.sha256(p.read_bytes()).hexdigest()
                  for p in sorted(output.rglob("*")) if p.is_file() and p.suffix != ".log"},
    }, indent=2) + "\n")
    print("candidate: " + str(output))


if __name__ == "__main__":
    main()

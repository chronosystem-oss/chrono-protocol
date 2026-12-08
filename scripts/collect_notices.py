#!/usr/bin/env python3
#
# chrono-protocol
# collect_notices.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Collect a conservative dependency notice review packet, not license approval."""
import hashlib
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import uuid
import urllib.error
import urllib.parse
import urllib.request

LEGAL = re.compile(r"^(LICENSE|LICENCE|COPYING|NOTICE|COPYRIGHT)([._-].*)?$", re.I)


def is_notice_path(path):
    if path.suffix.lower() in (".rs", ".py", ".c", ".cc", ".cpp", ".h", ".hpp", ".js", ".ts", ".go"):
        return False
    return (bool(LEGAL.fullmatch(path.name)) or path.name.upper() == "AUTHORS"
            or any(part.upper() in ("LICENSE", "LICENSES", "LICENCE", "LICENCES")
                   for part in path.parts[:-1]))


def upstream_files(package, source, cache):
    """Read-only exact-commit retrieval, not a branch-head license substitution."""
    repository = urllib.parse.urlparse(package.get("repository") or "")
    parts = repository.path.strip("/").split("/")
    vcs = source / ".cargo_vcs_info.json"
    if repository.scheme != "https" or repository.netloc != "github.com" or len(parts) < 2 or not vcs.is_file():
        return []
    owner, name = parts[:2]
    name = name.removesuffix(".git")
    if not all(re.fullmatch(r"[A-Za-z0-9_.-]+", value) for value in (owner, name)):
        return []
    commit = json.loads(vcs.read_text()).get("git", {}).get("sha1", "")
    if not re.fullmatch(r"[a-f0-9]{40}", commit):
        return []
    key = owner + "-" + name + "-" + commit
    if key not in cache:
        request = urllib.request.Request(f"https://api.github.com/repos/{owner}/{name}/git/trees/{commit}?recursive=1",
                                         headers={"User-Agent": "chrono-protocol-notice-review"})
        with urllib.request.urlopen(request, timeout=30) as response:
            tree = json.load(response)
        if tree.get("truncated"):
            raise ValueError("truncated upstream tree; notice inventory incomplete")
        files = []
        for node in tree["tree"]:
            path = Path(node["path"])
            if node["type"] != "blob" or not is_notice_path(path):
                continue
            if path.is_absolute() or ".." in path.parts or node.get("size", 0) > 1024 * 1024:
                raise ValueError("unsafe upstream notice entry")
            url = f"https://raw.githubusercontent.com/{owner}/{name}/{commit}/" + urllib.parse.quote(str(path), safe="/")
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "chrono-protocol-notice-review"}), timeout=30) as response:
                content = response.read(1024 * 1024 + 1)
            if len(content) > 1024 * 1024 or hashlib.sha1(b"blob " + str(len(content)).encode() + b"\0" + content).hexdigest() != node["sha"]:
                raise ValueError("upstream notice blob hash mismatch")
            files.append((path, content, {"url": url, "commit": commit, "gitBlobSHA1": node["sha"]}))
        cache[key] = files
    return cache[key]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fetch-missing", action="store_true", help="read exact recorded upstream commits over HTTPS")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    output = root / ".cache/notices" / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    packages = {}
    for component in ("e2ee-protocol", "e2ee-ratchet-contract", "e2ee-mls", "e2ee-media"):
        command = ["cargo", "metadata", "--locked", "--offline", "--format-version", "1",
                   "--manifest-path", str(root / "core" / component / "Cargo.toml")]
        run = subprocess.run(command, text=True, capture_output=True)
        (output / (component + "-metadata.log")).write_text(run.stderr)
        run.check_returncode()
        for package in json.loads(run.stdout)["packages"]:
            key = package["id"]
            if key not in packages:
                packages[key] = (package, [])
            packages[key][1].append(component)
    records = []
    upstream_cache = {}
    retrieval_failures = []
    for package, components in sorted(packages.values(), key=lambda value: (value[0]["name"], value[0]["version"])):
        source = Path(package["manifest_path"]).parent.resolve()
        third_party = package["source"] is not None or source.is_relative_to(root / "core/e2ee-mls/vendor")
        record = {"name": package["name"], "version": package["version"],
                  "source": package["source"], "declaredLicense": package["license"],
                  "components": sorted(set(components)), "thirdParty": third_party,
                  "files": [], "approval": "pending"}
        if third_party:
            chosen = set()
            for path in source.rglob("*"):
                if path.is_file() and is_notice_path(path.relative_to(source)):
                    chosen.add(path)
            if package.get("license_file"):
                candidate = Path(package["license_file"])
                chosen.add(candidate if candidate.is_absolute() else source / candidate)
            destination = output / "files" / (package["name"] + "-" + package["version"])
            for path in sorted(chosen):
                if path.is_symlink() or not path.resolve().is_relative_to(source) or not path.is_file():
                    raise ValueError("unsafe or missing notice file")
                relative = path.relative_to(source)
                target = destination / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, target)
                record["files"].append({"path": str(relative), "bytes": path.stat().st_size,
                                        "sha256": hashlib.sha256(path.read_bytes()).hexdigest()})
            if not record["files"] and args.fetch_missing:
                try:
                    for relative, content, origin in upstream_files(package, source, upstream_cache):
                        target = destination / "upstream-review" / relative
                        target.parent.mkdir(parents=True, exist_ok=True)
                        target.write_bytes(content)
                        record["files"].append({"path": str(Path("upstream-review") / relative),
                            "bytes": len(content), "sha256": hashlib.sha256(content).hexdigest(),
                            "origin": origin, "applicabilityReview": "pending; project-wide conservative superset"})
                except (urllib.error.URLError, ValueError, KeyError) as error:
                    retrieval_failures.append({"package": package["name"], "error": str(error)})
        records.append(record)
    sodium = root / ".cache/libsodium/build/libsodium-1.0.22/LICENSE"
    if sodium.is_symlink() or not sodium.is_file():
        raise ValueError("verified sodium source/license missing")
    target = output / "files/libsodium-1.0.22/LICENSE"
    target.parent.mkdir(parents=True)
    shutil.copyfile(sodium, target)
    report = {"scope": "Conservative Cargo resolution incl. optional/build/dev dependencies plus external sodium; not exact binary SBOM",
              "packages": records, "sodium": {"version": "1.0.22", "license": "ISC",
              "licenseSHA256": hashlib.sha256(sodium.read_bytes()).hexdigest()},
              "outboundLicenseSelected": (root / "LICENSE").is_file(), "outboundLicense": "MIT (Chronosystem-authored code only)", "legalApproval": False,
              "upstreamRetrievalFailures": retrieval_failures,
              "missingThirdPartyNoticeFiles": [r["name"] + "-" + r["version"] for r in records if r["thirdParty"] and not r["files"]]}
    (output / "inventory.json").write_text(json.dumps(report, indent=2) + "\n")
    print("notice review packet: " + str(output / "inventory.json"))
    print("packages: " + str(len(records)) + "; missing notice files: " + str(len(report["missingThirdPartyNoticeFiles"])))


if __name__ == "__main__":
    main()

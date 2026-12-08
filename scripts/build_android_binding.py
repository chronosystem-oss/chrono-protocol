#!/usr/bin/env python3
#
# chrono-protocol
# build_android_binding.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Build a private JNI AAR and fresh debug probe APK, never install or publish."""
import argparse
import hashlib
import json
import os
import re
import stat
from pathlib import Path, PurePosixPath
import shutil
import subprocess
import uuid
import zipfile



NATIVE_INPUT_NAMES = ("libchrono_protocol_mls_ffi.so", "libchrono_protocol_media.so")


def load_input_manifest(path):
    data = path.read_bytes()
    value = json.loads(data)
    if (not isinstance(value, dict) or set(value) != {"schemaVersion", "kind", "abi", "libraries"}
            or type(value["schemaVersion"]) is not int or value["schemaVersion"] != 1
            or value["kind"] != "android-native-candidate" or value["abi"] != "arm64-v8a"
            or not isinstance(value["libraries"], dict) or set(value["libraries"]) != set(NATIVE_INPUT_NAMES)
            or any(not isinstance(v, str) or not re.fullmatch(r"[0-9a-f]{64}", v)
                   for v in value["libraries"].values())):
        raise ValueError("invalid exact Android candidate input manifest")
    return value["libraries"], hashlib.sha256(data).hexdigest()


def regular_descriptor(path):
    descriptor = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    try:
        if not stat.S_ISREG(os.fstat(descriptor).st_mode):
            raise ValueError("native input must be a regular non-symlink file")
    except BaseException:
        os.close(descriptor)
        raise
    return descriptor


def hash_regular(path):
    with os.fdopen(regular_descriptor(path), "rb") as source:
        digest = hashlib.sha256()
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
        return digest.hexdigest()


def verify_inputs(directory, expected):
    for name, digest in expected.items():
        if hash_regular(directory / name) != digest:
            raise ValueError("native candidate input hash mismatch")


def copy_inputs(directory, destination, expected):
    verify_inputs(directory, expected)
    for name, digest in expected.items():
        descriptor = regular_descriptor(directory / name)
        with os.fdopen(descriptor, "rb") as source, (destination / name).open("xb") as target:
            if not stat.S_ISREG(os.fstat(source.fileno()).st_mode):
                raise ValueError("native input must be regular")
            shutil.copyfileobj(source, target)
        if hash_regular(destination / name) != digest:
            raise ValueError("copied native candidate hash mismatch")
    verify_inputs(directory, expected)


def verify_archive_native(path, prefix, expected):
    with zipfile.ZipFile(path) as archive:
        for name, digest in expected.items():
            entry = prefix + name
            if archive.namelist().count(entry) != 1 or hashlib.sha256(archive.read(entry)).hexdigest() != digest:
                raise ValueError("assembled native candidate hash mismatch")


def verify_archive_notices(path, prefix, files):
    with zipfile.ZipFile(path) as archive:
        names = [name[len(prefix):] for name in archive.namelist()
                 if name.startswith(prefix) and not name.endswith("/")]
        if len(names) != len(set(names)) or set(names) != set(files):
            raise ValueError("assembled notice membership mismatch")
        for name, digest in files.items():
            if hashlib.sha256(archive.read(prefix + name)).hexdigest() != digest:
                raise ValueError("assembled notice hash mismatch")


def validate_consumer_archive(path):
    """Reject unsafe/bomb members before extracting a user-supplied consumer AAR."""
    with zipfile.ZipFile(path) as archive:
        seen = set(); total = 0
        for entry in archive.infolist():
            name = entry.filename
            if (entry.orig_filename != name or name in seen or name.startswith("/") or (PurePosixPath(name).as_posix() + ("/" if name.endswith("/") else "")) != name or "\\" in name or ".." in name.split("/")
                    or (entry.external_attr >> 16) & 0o170000 == 0o120000):
                raise ValueError("unsafe consumer AAR member")
            seen.add(name); total += entry.file_size
            if entry.file_size > 256*1024*1024 or total > 512*1024*1024:
                raise ValueError("consumer AAR budget exceeded")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("libraries", type=Path, help="candidate Android arm64 Release directory")
    parser.add_argument("--input-manifest", required=True, type=Path, help="explicit exact candidate .so hashes, not admission approval")
    parser.add_argument("--notices", required=True, type=Path, help="complete collector inventory.json with actual legal files")
    parser.add_argument("--consume-aar", type=Path, help="explicit assembled AAR for the dummy consumer APK")
    parser.add_argument("--consumer-sha256", help="expected SHA256 of that exact AAR")
    args = parser.parse_args()
    if bool(args.consume_aar) != bool(args.consumer_sha256):
        raise ValueError("consumer AAR and digest must be supplied together")
    if args.consume_aar and (not re.fullmatch("[0-9a-f]{64}", args.consumer_sha256)
            or hash_regular(args.consume_aar) != args.consumer_sha256):
        raise ValueError("consumer AAR hash mismatch")
    from runtime_notices import copy_distribution_notices, verify_notice_tree
    expected_inputs, input_manifest_sha = load_input_manifest(args.input_manifest)
    root = Path(__file__).resolve().parents[1]
    sdk = Path(os.environ["ANDROID_SDK_ROOT"]).resolve(strict=True)
    ndk = Path(os.environ["ANDROID_NDK_HOME"]).resolve(strict=True)
    java = Path(os.environ["JAVA_HOME"]).resolve(strict=True) / "bin"
    tools = sdk / "build-tools/36.1.0"
    android = sdk / "platforms/android-36/android.jar"
    host = "darwin-x86_64" if os.uname().sysname == "Darwin" else "linux-x86_64"
    native_tools = ndk / "toolchains/llvm/prebuilt" / host / "bin"
    libraries = args.libraries.resolve(strict=True)
    output = root / ".cache/android-bindings" / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    native = output / "jni/arm64-v8a"
    native.mkdir(parents=True)
    notices = output / "distribution-notices"
    notice_proof = copy_distribution_notices(root, args.notices, notices)
    records = []
    copy_inputs(libraries, native, expected_inputs)

    def run(name, command):
        with (output / (name + ".log")).open("xb") as log:
            subprocess.run([str(v) for v in command], cwd=root, stdout=log, stderr=subprocess.STDOUT, check=True)

    bridge = native / "libchrono_protocol_jni.so"
    run("native", [native_tools / "aarch64-linux-android26-clang", "-shared", "-fPIC", "-O2",
        "-std=c11", "-Wall", "-Wextra", "-Werror", "-Wl,-z,max-page-size=16384", "-Wl,-z,defs",
        "-I", root / "core/e2ee-mls/ffi/include", "-I", root / "core/e2ee-media/include",
        root / "packages/android/native_bridge.c", "-L", native,
        "-lchrono_protocol_mls_ffi", "-lchrono_protocol_media", "-o", bridge])
    verify_inputs(native, expected_inputs)
    for path in sorted(native.glob("*.so")):
        headers = subprocess.check_output([str(native_tools / "llvm-readelf"), "-lW", str(path)], text=True)
        align = [int(line.split()[-1], 0) for line in headers.splitlines() if line.strip().startswith("LOAD")]
        if not align or any(value < 16384 for value in align):
            raise ValueError("Android LOAD alignment rejected")
        records.append({"file": path.name, "sha256": hashlib.sha256(path.read_bytes()).hexdigest(), "loadAlignments": align})
    classes = output / "classes"; classes.mkdir()
    public = root / "packages/android/java/jp/co/chrono/protocol/NativeBridge.java"
    run("public-java", [java / "javac", "--release", "17", "-Xlint:all", "-Werror", "-d", classes, public])
    jar = output / "classes.jar"
    run("public-jar", [java / "jar", "cf", jar, "-C", classes, "."])
    manifest = output / "AndroidManifest.xml"
    manifest.write_text('<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="jp.co.chrono.protocol"><uses-sdk android:minSdkVersion="26"/></manifest>\n')
    aar = output / "chrono-protocol-arm64.aar"
    with zipfile.ZipFile(aar, "x", zipfile.ZIP_DEFLATED) as archive:
        for path in (jar, manifest): archive.write(path, path.name)
        archive.write(root / "packages/android/proguard.txt", "proguard.txt")
        archive.write(root / "LICENSE", "META-INF/LICENSE")
        archive.write(root / "LICENSE-SCOPE.md", "META-INF/LICENSE-SCOPE.md")
        archive.write(root / "THIRD-PARTY.md", "META-INF/THIRD-PARTY.md")
        for path in sorted(native.glob("*.so")): archive.write(path, "jni/arm64-v8a/" + path.name)
        for name in sorted(notice_proof["files"]):
            archive.write(notices / name, "assets/chrono-protocol-notices/" + name)
    assembled_native = {record["file"]: record["sha256"] for record in records}
    verify_archive_native(aar, "jni/arm64-v8a/", assembled_native)
    verify_archive_notices(aar, "assets/chrono-protocol-notices/", notice_proof["files"])
    # The test APK consumes the assembled AAR, not source-tree libraries/classes.
    if args.consume_aar:
        verify_archive_native(args.consume_aar, "jni/arm64-v8a/", assembled_native)
        verify_archive_notices(args.consume_aar, "assets/chrono-protocol-notices/", notice_proof["files"])
        validate_consumer_archive(args.consume_aar)
        if hash_regular(args.consume_aar) != args.consumer_sha256:
            raise ValueError("consumer AAR changed")
        aar = args.consume_aar.resolve(strict=True)
    consumed = output / "aar-consumer"; consumed.mkdir()
    with zipfile.ZipFile(aar) as archive: archive.extractall(consumed)
    verify_inputs(consumed / "jni/arm64-v8a", assembled_native)
    consumed_notices = consumed / "assets/chrono-protocol-notices"
    verify_notice_tree(consumed_notices, notice_proof["files"])
    probe_classes = output / "probe-classes"; probe_classes.mkdir()
    run("probe-java", [java / "javac", "--release", "17", "-Xlint:all", "-Werror", "-cp",
        str(android) + os.pathsep + str(consumed / "classes.jar"), "-d", probe_classes,
        root / "tests/android/jp/co/chrono/protocol/NativeBridgeProbe.java",
        root / "tests/android/jp/co/chrono/protocol/ProbeActivity.java"])
    probe_jar = output / "probe.jar"
    run("probe-jar", [java / "jar", "cf", probe_jar, "-C", probe_classes, "."])
    dex = output / "dex"; dex.mkdir()
    run("dex", [tools / "d8", "--min-api", "26", "--lib", android, "--output", dex,
                consumed / "classes.jar", probe_jar])
    diagnostic = output / "libchrono_protocol_probe_io.so"
    run("io-diagnostic", [native_tools / "aarch64-linux-android26-clang", "-shared", "-fPIC", "-O2",
        "-std=c11", "-Wall", "-Wextra", "-Werror", "-Wl,-z,max-page-size=16384",
        root / "tests/android/native_io_probe.c", "-o", diagnostic])
    package = "jp.co.chrono.protocol.probe.p" + output.name[:12]
    probe_manifest = output / "ProbeManifest.xml"
    probe_manifest.write_text('<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="' + package + '">'
        '<uses-sdk android:minSdkVersion="26" android:targetSdkVersion="36"/>'
        '<application android:debuggable="true" android:testOnly="true" android:allowBackup="false" android:extractNativeLibs="false" android:hasCode="true">'
        '<activity android:name="jp.co.chrono.protocol.ProbeActivity" android:exported="true"/>'
        '</application></manifest>\n')
    unsigned = output / "unsigned.apk"
    run("apk-link", [tools / "aapt2", "link", "-o", unsigned, "--manifest", probe_manifest, "-I", android])
    with zipfile.ZipFile(unsigned, "a", zipfile.ZIP_STORED) as archive:
        archive.write(dex / "classes.dex", "classes.dex")
        for path in sorted((consumed / "jni/arm64-v8a").glob("*.so")):
            archive.write(path, "lib/arm64-v8a/" + path.name)
        archive.write(diagnostic, "lib/arm64-v8a/" + diagnostic.name)
        for name in sorted(notice_proof["files"]):
            archive.write(consumed_notices / name, "assets/chrono-protocol-notices/" + name)
    aligned = output / "aligned.apk"
    run("align", [tools / "zipalign", "-P", "16", "-f", "4", unsigned, aligned])
    # Disposable debug key is generated only in ignored output, never a release key.
    store = output / "debug.p12"
    run("debug-key", [java / "keytool", "-genkeypair", "-keystore", store, "-storepass", "android",
        "-keypass", "android", "-alias", "debug", "-keyalg", "RSA", "-keysize", "2048",
        "-validity", "2", "-dname", "CN=Disposable E2EE Probe"])
    apk = output / "probe.apk"
    run("sign", [tools / "apksigner", "sign", "--ks", store, "--ks-pass", "pass:android",
        "--out", apk, aligned])
    run("verify", [tools / "apksigner", "verify", "--verbose", apk])
    run("alignment-check", [tools / "zipalign", "-c", "-P", "16", "-v", "4", apk])
    verify_inputs(libraries, expected_inputs)
    verify_inputs(native, assembled_native)
    verify_archive_native(aar, "jni/arm64-v8a/", assembled_native)
    verify_archive_native(apk, "lib/arm64-v8a/", assembled_native)
    verify_notice_tree(notices, notice_proof["files"])
    verify_notice_tree(consumed_notices, notice_proof["files"])
    verify_archive_notices(aar, "assets/chrono-protocol-notices/", notice_proof["files"])
    verify_archive_notices(apk, "assets/chrono-protocol-notices/", notice_proof["files"])
    if args.consume_aar and hash_regular(args.consume_aar) != args.consumer_sha256:
        raise ValueError("consumer AAR changed during assembly")
    (output / "receipt.json").write_text(json.dumps({"package": package,
        "aar": str(aar), "aarSHA256": hashlib.sha256(aar.read_bytes()).hexdigest(),
        "apk": str(apk), "apkSHA256": hashlib.sha256(apk.read_bytes()).hexdigest(),
        "native": records, "debugOnly": True, "published": False,
        "notices": notice_proof,
        "inputManifestSHA256": input_manifest_sha, "candidateInputHashes": expected_inputs,
        "inputStatus": "candidate-hash-verified-not-previously-admitted",
        "scope": "arm64/API26 JNI subset; app owns authorization, persistence and key custody",
    }, indent=2) + "\n")
    print("receipt: " + str(output / "receipt.json"))


if __name__ == "__main__":
    main()

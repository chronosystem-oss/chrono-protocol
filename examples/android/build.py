#!/usr/bin/env python3
#
# chrono-protocol
# build.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Build a local test-only APK from an explicitly hash-pinned SDK AAR. Never install/publish."""
import argparse
import hashlib
import io
import os
from pathlib import Path
import subprocess
import sys
import uuid
import zipfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
from build_android_binding import validate_consumer_archive

def extract_verified_aar(path, expected_digest, destination):
    # Freeze the exact verified bytes. Validation/extraction must not reopen a
    # user-owned path that can be replaced after its digest was checked.
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != expected_digest:
        raise ValueError('AAR digest mismatch')
    validate_consumer_archive(io.BytesIO(data))
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        archive.extractall(destination)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--aar', type=Path, required=True)
    parser.add_argument('--sha256', required=True)
    args = parser.parse_args()
    # Verify signature separately with a trusted publisher key, then supply its hash.
    sdk = Path(os.environ['ANDROID_HOME'])
    java = Path(os.environ['JAVA_HOME']) / 'bin'
    tools = sdk / 'build-tools/36.1.0'
    android = sdk / 'platforms/android-36/android.jar'
    out = ROOT / '.cache/examples-android' / uuid.uuid4().hex
    out.mkdir(parents=True)
    aar = out / 'aar'
    extract_verified_aar(args.aar, args.sha256, aar)
    if not (aar/'assets/chrono-protocol-notices').is_dir():
        raise ValueError('SDK distribution notices required')
    def run(*cmd):
        subprocess.run([str(x) for x in cmd], check=True)
    classes=out/'classes'; classes.mkdir()
    run(java/'javac','--release','17','-Xlint:all','-Werror','-cp',str(android)+os.pathsep+str(aar/'classes.jar'),
        '-d',classes,*sorted((ROOT/'examples/android/src').glob('*.java')))
    jar=out/'example.jar'; run(java/'jar','cf',jar,'-C',classes,'.')
    dex=out/'dex'; dex.mkdir()
    run(tools/'d8','--min-api','26','--lib',android,'--output',dex,aar/'classes.jar',jar)
    unsigned=out/'unsigned.apk'
    run(tools/'aapt2','link','-o',unsigned,'--manifest',ROOT/'examples/android/AndroidManifest.xml','-I',android)
    with zipfile.ZipFile(unsigned,'a',zipfile.ZIP_STORED) as archive:
        archive.write(dex/'classes.dex','classes.dex')
        for source in sorted((aar/'jni/arm64-v8a').glob('*.so')):
            archive.write(source,'lib/arm64-v8a/'+source.name)
        for source in sorted((aar/'assets').rglob('*')):
            if source.is_file(): archive.write(source,source.relative_to(aar).as_posix())
    aligned=out/'aligned.apk'; run(tools/'zipalign','-P','16','-f','4',unsigned,aligned)
    # New disposable, two-day local debug identity; never a release signature.
    store=out/'debug.p12'
    run(java/'keytool','-genkeypair','-keystore',store,'-storepass','android','-keypass','android',
        '-alias','debug','-keyalg','RSA','-keysize','2048','-validity','2','-dname','CN=Disposable Chrono Example')
    apk=out/'example.apk'
    run(tools/'apksigner','sign','--ks',store,'--ks-pass','pass:android','--out',apk,aligned)
    run(tools/'apksigner','verify',apk)
    run(tools/'zipalign','-c','-P','16','4',apk)
    print(apk)

if __name__ == '__main__': main()

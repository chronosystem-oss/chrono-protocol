# Reproduce scoped acceptance

<!-- doc-languages:start -->
**English** | [日本語](REPRODUCE-ACCEPTANCE.ja.md) | [Français](REPRODUCE-ACCEPTANCE.fr.md) | [Español](REPRODUCE-ACCEPTANCE.es.md) | [العربية](REPRODUCE-ACCEPTANCE.ar.md) | [简体中文](REPRODUCE-ACCEPTANCE.zh-Hans.md) | [繁體中文](REPRODUCE-ACCEPTANCE.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

Use new output locations when investigating a failure; retain the failed output
and do not relabel it as success. Dependencies and public vectors remain locked.
Passing unchanged tests need not be repeated merely for a new commit or document.

## Host

1. Read the prerequisites in README. Build verified libsodium with
   `python3 scripts/build_sodium_host.py`; configure its static library directory.
2. Run `sh scripts/test.sh` only when full component validation is justified.
   For the dependency pair changed on 2026-10-28, only the MLS workspace was
   repeated; media 104/protocol 25/contract 9 results were reused.
3. Set CARGO_TARGET_DIR to an owned build location. On Darwin set one explicit
   MACOSX_DEPLOYMENT_TARGET for all native/Rust/C steps. This acceptance used 27.0
   with full Xcode 27.2-rc; it is not an older-system compatibility promise.
4. Build `sh scripts/build_release.sh`, then check
   `sh scripts/test_c_abi.sh "$CARGO_TARGET_DIR/release" static` and `shared`
   separately. The Darwin wrapper disables release stripping for procedural
   macros too; the original LINKEDIT/zeroize_derive failures stay in the record.
5. For changed optimized protocol/archive paths, run the exact Release suites:

```sh
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-mls/Cargo.toml -p chrono-protocol-mls-ffi --test product_protocol
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-media/Cargo.toml --test history06_contract
```

Seal the final library build and repeat its external C consumers if those tests
rebuilt/overwrote the release libraries. Record the final artifact/header/lock
hashes together; a successful old artifact is not a receipt for new bytes.

## Isolated native memory

`python3 scripts/measure_native_memory.py` builds/selects exactly two existing
integration-test binaries and runs one registered case per process. It writes a
new ignored `.cache/measurements/<uuid>` receipt/log set, validates onePASS and
OS-specific accounting units, and refuses ambiguous/zero-case results.

The original two measurements used equivalent direct `/usr/bin/time -l`
invocations of the already-built binaries. The reusable wrapper is syntax and
accounting-parser tested; it was not used to manufacture a second set of same
measurements. Darwin maxRSS is bytes; Linux time -v reports kbytes. Debug-profile
streaming results are not iOS application memory, release throughput, 100k MLS
deliveries or full SDK memory certification.

## Mobile MLS cross-builds

Install the matching Rust targets and independently verify the Xcode/NDK tools.
The scripts do not download toolchains or execute simulator/device code:

```sh
sh scripts/build_mls_mobile.sh ios-sim
sh scripts/build_mls_mobile.sh android
```

The iOS script requires a full DEVELOPER_DIR and uses iOS 17.0. Android requires
ANDROID_NDK_HOME (accepted run: NDK 30/API 26) and requests 16KiB ELF alignment.
Inspect the generated platform/deployment/LOAD headers independently. Successful
cross-compilation does not prove runtime interoperation, APK packaging, Files,
Keychain, Push or media-library target admission. Those remain separate gates.

The equivalent explicit environment commands were executed for this acceptance;
the wrapper's shell syntax was checked without needlessly rebuilding identical
artifacts solely to exercise a new shell entry point.

## Subsequent native runtime evidence

The earlier cross-build-only scope above is historical. The [mobile procedure](REPRODUCE-MOBILE.md)
now reproduces MLS/media suites, external C callers and cross-OS dummy fixtures.
See [validation scope](VALIDATION.md) and the public provenance records for executed
results and remaining limits; raw maintenance records are private.

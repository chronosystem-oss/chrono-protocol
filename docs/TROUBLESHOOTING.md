# Integration questions and troubleshooting

<!-- doc-languages:start -->
**English** | [日本語](TROUBLESHOOTING.ja.md) | [Français](TROUBLESHOOTING.fr.md) | [Español](TROUBLESHOOTING.es.md) | [العربية](TROUBLESHOOTING.ar.md) | [简体中文](TROUBLESHOOTING.zh-Hans.md) | [繁體中文](TROUBLESHOOTING.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

| Symptom / question | Explanation and action |
| --- | --- |
| SPM says `Artifacts/` is missing | The source checkout intentionally excludes binaries. Use the generated local package from `prepare_apple_package.py`, or prepare verified artifacts before generating the example project. |
| iOS simulator linker asks for x86_64 | Current candidate slices are arm64 only. Use Apple Silicon and an explicit arm64 simulator. The example fixes `ARCHS: arm64`. |
| Android AAR hash/signature rejected | Stop. Verify the exact candidate through a separately pinned publisher key. Do not replace the expected hash with a hash supplied by the same untrusted download. |
| Browser cannot load `/sdk/src/index.js` | Give the demo server the build output's `package/` directory containing `src/`, `wasm/`, `node_modules/`. It validates those prerequisites at startup. |
| Browser API rejects window execution | Use a dedicated module Worker. UI code only handles sanitized status; crypto/private state stay in the worker. |
| `evaluateSeparate` returned empty state | It means no replacement of the committed snapshot, not erasure. |
| Evaluation succeeded but DB commit failed | Do not deliver provisional ciphertext, publish plaintext or ACK. Reload state/revision and reevaluate. |
| IndexedDB was evicted or external unlock key is lost | Use authenticated recovery/re-enrollment. Never silently reuse a stale identity/state; an independent anchor is needed to detect complete database rollback. |
| Does the SDK store keys automatically? | No native Keychain/Keystore policy is installed. BrowserVault default key persistence has a different threat model from external-key mode; see the Web README. |
| Are plaintext, signing keys or real accounts needed in examples? | No. Fixed public identities are demo fixtures. Debug keys are disposable and excluded from source. |
| Does a 100k history result prove fast MLS delivery? | No: application backup/restore includes DB/files and used original product libraries. It is not 100k network messages or a standalone SDK throughput benchmark. |
| Should I rerun all tests for a translation? | No. Check documentation coverage, links and guarded export. Reuse unchanged core evidence; rerun only affected boundaries for code/tool/input changes or missing proof. |

No secret material belongs in an issue, screenshot or log. Preserve failed run
receipts, candidate hashes, tool versions and exact ownership. Clean only the
newly created test item/app after verification; never purge by namespace prefix.

[Start here](GETTING-STARTED.md) · [Web storage](../packages/web/README.md) ·
[Packages and signatures](PACKAGES.md) · [Security](../SECURITY.md).

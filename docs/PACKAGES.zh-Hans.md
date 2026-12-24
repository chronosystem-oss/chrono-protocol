# 软件包与分发签名

<!-- doc-languages:start -->
[English](PACKAGES.md) | [日本語](PACKAGES.ja.md) | [Français](PACKAGES.fr.md) | [Español](PACKAGES.es.md) | [العربية](PACKAGES.ar.md) | **简体中文** | [繁體中文](PACKAGES.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](PACKAGES.md) · 2026-12-12

Apple使用生成的本地SPM，包含Swift actor与两个XCFramework。Android把验证后的AAR与POM输出到本地Maven。Web npm tarball包含ESM、类型、WASM与固定sodium依赖。尚未向注册表发布。

Rust 1.99.1分别重建了iOS设备／模拟器和Android产物。专用虚拟设备验证了4项SPM测试、实际使用Maven AAR的APK及双向消息／媒体交换。Node/Chromium Worker验证了原生兼容附件、断网加密DB/CAS、取消、保存失败回滚和世代失效。这不代表新版已验证最低OS或实机性能。

minisign签署版本、精确文件列表和哈希；通过独立可信渠道固定公钥并校验预期版本。SwiftPM校验和、Apple代码签名、Maven PGP与npm/OIDC来源证明作用不同。ad-hoc／测试密钥不能用于正式分发。先完成打包再正式签名，随后重新生成ZIP及最终校验和。

最终限定检查修复了签名期间manifest差替、打包混入本地配置、Web读取失败／页面恢复、Android测试输入与清理边界。针对改动做复现与回归，不重跑未变的密码／实机性能测试。分发包含7种locale的README，跨文档链接指向同一版本的源码标签，推送该标签后即可访问。

版本为`1.38.0`。SwiftPM发布准备使用源代码的Git标签`v1.38.0`；Package.swift没有包版本字段。GitHub release仅包含源代码，尚未向注册表发布软件包。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

校验预期版本与精确文件清单，通过独立于产物的可信渠道固定公钥。checksum与发布者签名不同；一次性／ad-hoc签名不是正式签名。不把私钥、证书或token加入源码。

预发行且未推荐生产。外部审计可选／未实施，内部审查、缺陷修复、技术验收、依赖许可义务和私密报告渠道仍必要。源码公开与正式分发分别判定。

## 共用运行示例与图（原文）

```sh
# Collect complete legal materials, after the native sodium setup in existing guides.
python3 scripts/collect_notices.py --fetch-missing
# Keep NOTICE_INVENTORY as the inventory.json path printed above.

# Apple: native candidate assembly remains in package_apple_candidate.py.
python3 scripts/prepare_apple_package.py "$APPLE_CANDIDATE" \
  --unsigned-test-input --codesign-identity -
# Use the generated package path with SwiftPM/Xcode, not the source directory
# whose ignored Artifacts/ inputs have not been prepared.

# Android: native input is the exact candidate AAR from build_android_binding.py.
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar="$ANDROID_CANDIDATE_AAR" \
  -PchronoCandidateSHA256="$ANDROID_CANDIDATE_SHA256" \
  -PchronoUnsignedLocalCandidate=true

# Web: wasm32 target + exact wasm-bindgen CLI must be installed first.
python3 scripts/build_web_package.py --notices "$NOTICE_INVENTORY"
```

```sh
# Secret key file comes from external local/CI secret storage. Never commit it.
CHRONO_SIGNING_KEY_FILE="$EXTERNAL_SECRET_KEY" \
  python3 scripts/sign_package.py sign "$PAYLOAD_DIRECTORY" --version 1.38.0
python3 scripts/sign_package.py verify "$PAYLOAD_DIRECTORY" --version 1.38.0 \
  --public-key "$PINNED_PUBLIC_KEY"
```

```sh
python3 -m unittest discover -s scripts/tests -p test_package_signatures.py -v
# Real local payloads, disposable signing key only:
python3 scripts/test_signed_packages.py --apple "$GENERATED_SPM_PACKAGE" \
  --android "$LOCAL_MAVEN_REPOSITORY" --web "$NPM_TARBALL"
```


## 相关文档

- [Swift/SPM接口](../packages/apple/README.zh-Hans.md)
- [Android AAR/Java接口](../packages/android/README.zh-Hans.md)
- [Web/WASM与加密存储接口](../packages/web/README.zh-Hans.md)
- [`PACKAGE-VALIDATION-20261029.json`](../provenance/PACKAGE-VALIDATION-20261029.json)
- [发布与生产准入条件](RELEASE-GATES.zh-Hans.md)
- [`TOOLCHAIN-1.99.1-VALIDATION-20261029.json`](../provenance/TOOLCHAIN-1.99.1-VALIDATION-20261029.json)
- [`SDK-CONTINUATION-20261029.json`](../provenance/SDK-CONTINUATION-20261029.json)
- [发布准备步骤](../release/SETUP.zh-Hans.md)
- [验证范围](VALIDATION.zh-Hans.md)

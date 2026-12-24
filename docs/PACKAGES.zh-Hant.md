# 套件與散布簽章

<!-- doc-languages:start -->
[English](PACKAGES.md) | [日本語](PACKAGES.ja.md) | [Français](PACKAGES.fr.md) | [Español](PACKAGES.es.md) | [العربية](PACKAGES.ar.md) | [简体中文](PACKAGES.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](PACKAGES.md) · 2026-12-12

Apple使用產生的本機SPM，包含Swift actor與兩個XCFramework。Android將驗證後的AAR與POM輸出至本機Maven。Web npm tarball包含ESM、型別、WASM與固定sodium相依套件。尚未向登錄服務發布。

Rust 1.99.1分別重建iOS裝置／模擬器和Android產物。專用虛擬裝置驗證了4項SPM測試、實際使用Maven AAR的APK及雙向訊息／媒體交換。Node/Chromium Worker驗證了原生相容附件、離線加密DB/CAS、取消、儲存失敗回復和世代失效。這不代表新版已驗證最低OS或實機效能。

minisign簽署版本、精確檔案列表和雜湊；透過獨立可信管道固定公鑰並驗證預期版本。SwiftPM總和檢查、Apple程式碼簽章、Maven PGP與npm/OIDC來源證明作用不同。ad-hoc／測試金鑰不能用於正式散布。先完成封裝再正式簽章，之後重新產生ZIP及最終總和檢查。

最終限定檢查修正了簽章期間manifest替換、封裝混入本機設定、Web讀取失敗／頁面復原、Android測試輸入與清理界限。針對改動做重現與回歸，不重跑未變的密碼／實機效能測試。散布包含7種locale的README，跨文件連結指向同一版本的原始碼標籤，推送該標籤後即可存取。

版本為`1.38.0`。SwiftPM發布準備使用原始碼的Git標籤`v1.38.0`；Package.swift沒有套件版本欄位。GitHub release僅包含原始碼，尚未向登錄庫發布套件。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

驗證預期版本與精確檔案清單，透過獨立於產物的可信管道固定公鑰。checksum與發布者簽章不同；一次性／ad-hoc簽章不是正式簽章。不將私鑰、憑證或token加入原始碼。

預發行且未推薦正式採用。外部稽核為選擇性／未實施，內部審查、缺陷修正、技術驗收、相依授權義務和私密回報管道仍必要。原始碼公開與正式散布分別判定。

## 共用執行範例與圖（原文）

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


## 相關文件

- [Swift/SPM介面](../packages/apple/README.zh-Hant.md)
- [Android AAR/Java介面](../packages/android/README.zh-Hant.md)
- [Web/WASM與加密儲存介面](../packages/web/README.zh-Hant.md)
- [`PACKAGE-VALIDATION-20261029.json`](../provenance/PACKAGE-VALIDATION-20261029.json)
- [發布與正式採用條件](RELEASE-GATES.zh-Hant.md)
- [`TOOLCHAIN-1.99.1-VALIDATION-20261029.json`](../provenance/TOOLCHAIN-1.99.1-VALIDATION-20261029.json)
- [`SDK-CONTINUATION-20261029.json`](../provenance/SDK-CONTINUATION-20261029.json)
- [發布準備步驟](../release/SETUP.zh-Hant.md)
- [驗證範圍](VALIDATION.zh-Hant.md)

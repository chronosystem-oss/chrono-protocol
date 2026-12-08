# Android AAR/Java介面

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | **繁體中文**

[文件目錄](../../docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](README.md) · 2026-10-29

JNI/Java限定arm64-v8a、minSdk 26、Java 17，尚無其他ABI或Kotlin協程封裝。Gradle使用標準Java/Maven外掛，AGP屬於應用。驗證輸入AAR的SHA256、ZIP安全、JNI和通知，並組裝目前classes.jar。

本機座標`jp.co.chrono:chrono-protocol-android:1.0.0-rc.1`，未發布Central。PGP金鑰透過外部`CHRONO_MAVEN_SIGNING_KEY`和`CHRONO_MAVEN_SIGNING_PASSWORD`提供。本機未簽章測試需明確flag；正式金鑰缺少則失敗。NativeBridge在UI外呼叫，空sidecar保持原state。AAR不採用APK簽章。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

同步回傳前保持輸入緩衝，只釋放原始完整result一次，不單獨釋放子緩衝。Swift／JVM／JS／GC管理副本不保證徹底清除。

驗證預期版本與精確檔案清單，透過獨立於產物的可信管道固定公鑰。checksum與發布者簽章不同；一次性／ad-hoc簽章不是正式簽章。不將私鑰、憑證或token加入原始碼。

## 共用執行範例與圖（原文）

```sh
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar=/absolute/path/to/verified-candidate.aar \
  -PchronoCandidateSHA256=EXPECTED_SHA256 \
  -PchronoUnsignedLocalCandidate=true
```


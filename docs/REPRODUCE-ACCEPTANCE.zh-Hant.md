# 重現主機驗證

<!-- doc-languages:start -->
[English](REPRODUCE-ACCEPTANCE.md) | [日本語](REPRODUCE-ACCEPTANCE.ja.md) | [Français](REPRODUCE-ACCEPTANCE.fr.md) | [Español](REPRODUCE-ACCEPTANCE.es.md) | [العربية](REPRODUCE-ACCEPTANCE.ar.md) | [简体中文](REPRODUCE-ACCEPTANCE.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](REPRODUCE-ACCEPTANCE.md) · 2026-10-29

使用已驗證簽章的libsodium、固定lock以及新建且由測試獨占的輸出目錄。macOS明確指定完整Xcode和一致的`MACOSX_DEPLOYMENT_TARGET`；記錄的host27.0不是舊OS相容保證。Release包括程序巨集均保持`strip=none`。

只重測受影響邊界。若函式庫被覆寫，固定最終雜湊並重新驗證外部C靜態／動態使用端。記憶體測量每程序一個實際案例，檢查計數和RSS單位：Darwin為byte、Linux為kbyte。純文件變更不重跑效能測試。

## 必要契約與注意事項

結果僅適用記錄的輸入、版本、工具和環境。重用相同條件成功證據，僅重測變更、失敗或缺少證明的最小範圍。不將原失敗改寫成功，純文件變更不重測密碼／實機／效能。

## 共用執行範例與圖（原文）

```sh
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-mls/Cargo.toml -p chrono-protocol-mls-ffi --test product_protocol
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-media/Cargo.toml --test history06_contract
```

```sh
sh scripts/build_mls_mobile.sh ios-sim
sh scripts/build_mls_mobile.sh android
```


## 相關文件

- [重現行動端驗證](REPRODUCE-MOBILE.zh-Hant.md)
- [驗證範圍](VALIDATION.zh-Hant.md)

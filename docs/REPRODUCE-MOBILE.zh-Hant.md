# 重現行動端驗證

<!-- doc-languages:start -->
[English](REPRODUCE-MOBILE.md) | [日本語](REPRODUCE-MOBILE.ja.md) | [Français](REPRODUCE-MOBILE.fr.md) | [Español](REPRODUCE-MOBILE.es.md) | [العربية](REPRODUCE-MOBILE.ar.md) | [简体中文](REPRODUCE-MOBILE.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](REPRODUCE-MOBILE.md) · 2026-12-12

使用Rust1.100.1（已記錄的行動端執行使用1.99.1）及對應target、完整Xcode和已驗證NDK30。iOS部署下限17.0與host27.0分別設定。Android使用API26連結器與16KiB ELF對齊。不要覆寫既有sodium輸出，為各target指定獨立`CARGO_TARGET_DIR`。

建立專用simulator／AVD並明確指定UUID／serial。原生套件、外部C呼叫、互通性分別驗證。`chrono_mls_interop`與`chrono_media_interop`使用不同輸出名，只交換公開握手／密文，不傳私有快照。僅清理新建測試區域，保留失敗記錄。

## 必要契約與注意事項

結果僅適用記錄的輸入、版本、工具和環境。重用相同條件成功證據，僅重測變更、失敗或缺少證明的最小範圍。不將原失敗改寫成功，純文件變更不重測密碼／實機／效能。

## 共用執行範例與圖（原文）

```sh
python3 scripts/build_sodium_mobile.py ios-sim
python3 scripts/build_sodium_mobile.py android
```

```sh
cargo test --release --locked --target "$TARGET" --manifest-path core/e2ee-mls/Cargo.toml \
  -p chrono-protocol-mls-ffi --test product_protocol --no-run --message-format=json > "$OUTPUT/mls.jsonl"
cargo test --release --locked --target "$TARGET" --manifest-path core/e2ee-media/Cargo.toml \
  --test history06_contract --test history_ffi_contract --test cancel_contract \
  --no-run --message-format=json > "$OUTPUT/media.jsonl"
```

```sh
python3 scripts/test_mobile_native.py ios-sim --device "$SIMULATOR_UUID" \
  --artifacts "$IOS_OUTPUT/mls.jsonl" --artifacts "$IOS_OUTPUT/media.jsonl"
python3 scripts/test_mobile_native.py android --device "$EMULATOR_SERIAL" \
  --artifacts "$ANDROID_OUTPUT/mls.jsonl" --artifacts "$ANDROID_OUTPUT/media.jsonl"
```

```sh
python3 -O scripts/test_mobile_interop.py --simulator "$SIMULATOR_UUID" \
  --emulator "$EMULATOR_SERIAL" --ios-receipt "$IOS_PROBE_RECEIPT" \
  --android-receipt "$ANDROID_PROBE_RECEIPT"
python3 scripts/test_mobile_c_abi.py ios-sim "$IOS_RELEASE_DIRECTORY" --device "$SIMULATOR_UUID"
python3 scripts/test_mobile_c_abi.py android "$ANDROID_RELEASE_DIRECTORY" --device "$EMULATOR_SERIAL"
python3 -O -m unittest discover -s scripts/tests -p test_mobile_results.py -v
```


## 相關文件

- [驗證範圍](VALIDATION.zh-Hant.md)

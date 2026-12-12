# モバイル検証の再実行

<!-- doc-languages:start -->
[English](REPRODUCE-MOBILE.md) | **日本語** | [Français](REPRODUCE-MOBILE.fr.md) | [Español](REPRODUCE-MOBILE.es.md) | [العربية](REPRODUCE-MOBILE.ar.md) | [简体中文](REPRODUCE-MOBILE.zh-Hans.md) | [繁體中文](REPRODUCE-MOBILE.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](REPRODUCE-MOBILE.md) · 2026-12-12

Rust 1.100.1（記録済みのモバイル実行は1.99.1）と対象target、full Xcode、検証済みNDK30を使います。iOSのdeployment下限17.0とhost27.0は別設定です。AndroidはAPI26 linkerと16KiB ELF alignmentを使います。既存sodium出力を上書きせず、targetごとに別の`CARGO_TARGET_DIR`を指定します。

専用simulator／AVDを作りUUID／serialを明示します。ネイティブ試験・外部C呼出し・相互接続は別々の検証です。`chrono_mls_interop`と`chrono_media_interop`の出力名を分け、公開handshake／暗号文だけを交換します。private snapshotは転送しません。新規作成した試験領域だけを清掃し、失敗記録を残します。

## 必須の契約・注意

結果は記録された入力・版・ツール・環境の範囲に限ります。同一条件の成功証跡は再利用し、変更・失敗・未確認事項に関係する最小範囲を再試験します。元の失敗を成功へ書き換えず、文書変更だけで暗号／実機／性能を再測定しません。

## 共通の実行例・図（原文）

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


## 関連資料

- [検証範囲と未確認事項](VALIDATION.ja.md)

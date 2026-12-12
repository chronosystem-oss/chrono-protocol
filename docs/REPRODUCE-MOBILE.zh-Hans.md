# 复现移动端验证

<!-- doc-languages:start -->
[English](REPRODUCE-MOBILE.md) | [日本語](REPRODUCE-MOBILE.ja.md) | [Français](REPRODUCE-MOBILE.fr.md) | [Español](REPRODUCE-MOBILE.es.md) | [العربية](REPRODUCE-MOBILE.ar.md) | **简体中文** | [繁體中文](REPRODUCE-MOBILE.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](REPRODUCE-MOBILE.md) · 2026-12-12

使用Rust1.100.1（已记录的移动端运行使用1.99.1）及对应target、完整Xcode和已验证NDK30。iOS部署下限17.0与host27.0分别设置。Android使用API26链接器与16KiB ELF对齐。不要覆盖已有sodium输出，为各target指定独立`CARGO_TARGET_DIR`。

创建专用simulator／AVD并明确UUID／serial。原生套件、外部C调用、互操作分别验证。`chrono_mls_interop`与`chrono_media_interop`使用不同输出名，只交换公开握手／密文，不传私有快照。仅清理新建的测试区域，保留失败记录。

## 必要契约与注意事项

结果仅适用记录的输入、版本、工具和环境。复用相同条件成功证据，仅重测变更、失败或缺失证明的最小范围。不把原失败改写成功，纯文档变更不重测密码／实机／性能。

## 共用运行示例与图（原文）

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


## 相关文档

- [验证范围](VALIDATION.zh-Hans.md)

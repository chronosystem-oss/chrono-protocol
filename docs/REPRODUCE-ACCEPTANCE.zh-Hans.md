# 复现主机验证

<!-- doc-languages:start -->
[English](REPRODUCE-ACCEPTANCE.md) | [日本語](REPRODUCE-ACCEPTANCE.ja.md) | [Français](REPRODUCE-ACCEPTANCE.fr.md) | [Español](REPRODUCE-ACCEPTANCE.es.md) | [العربية](REPRODUCE-ACCEPTANCE.ar.md) | **简体中文** | [繁體中文](REPRODUCE-ACCEPTANCE.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](REPRODUCE-ACCEPTANCE.md) · 2026-10-29

使用已验证签名的libsodium、固定lock以及新建且由测试独占的输出目录。macOS明确指定完整Xcode和一致的`MACOSX_DEPLOYMENT_TARGET`；记录的host27.0不是旧OS兼容保证。Release包括过程宏均保持`strip=none`。

只重测受影响边界。若库被覆盖，固定最终哈希并重新验证外部C静态／动态消费者。内存测量每进程一个实际用例，检查计数和RSS单位：Darwin为byte、Linux为kbyte。纯文档变更不重跑性能测试。

## 必要契约与注意事项

结果仅适用记录的输入、版本、工具和环境。复用相同条件成功证据，仅重测变更、失败或缺失证明的最小范围。不把原失败改写成功，纯文档变更不重测密码／实机／性能。

## 共用运行示例与图（原文）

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


## 相关文档

- [复现移动端验证](REPRODUCE-MOBILE.zh-Hans.md)
- [验证范围](VALIDATION.zh-Hans.md)

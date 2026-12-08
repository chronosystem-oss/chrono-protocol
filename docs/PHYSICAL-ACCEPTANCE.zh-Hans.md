# Apple实机限定验证

<!-- doc-languages:start -->
[English](PHYSICAL-ACCEPTANCE.md) | [日本語](PHYSICAL-ACCEPTANCE.ja.md) | [Français](PHYSICAL-ACCEPTANCE.fr.md) | [Español](PHYSICAL-ACCEPTANCE.es.md) | [العربية](PHYSICAL-ACCEPTANCE.ar.md) | **简体中文** | [繁體中文](PHYSICAL-ACCEPTANCE.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](PHYSICAL-ACCEPTANCE.md) · 2026-10-29

用明确授权的两台iPhone和外部署名设置运行隔离虚构应用。prepare不构建或安装；后续xcodebuild可能向开发者账户注册测试ID。不操作既有SafeTap或账户。

smoke检查C/Swift、文件及解锁状态Keychain；conversation检查各机内双端；cross只传公开KeyPackage/Welcome／密文，不传私有状态或明文。文件保护仅验证调用方指定属性的测试输入，不保证所有输出。锁屏拒绝、Push、Files及大规模性能单独验证。

## 必要契约与注意事项

结果仅适用记录的输入、版本、工具和环境。复用相同条件成功证据，仅重测变更、失败或缺失证明的最小范围。不把原失败改写成功，纯文档变更不重测密码／实机／性能。

## 共用运行示例与图（原文）

```mermaid
flowchart LR
 A[Candidate device slice] --> B[Cross-compile only]
 B --> C[Physical execution unverified]
 classDef pending fill:#fee2e2,color:#111827
 class A,B,C pending
```

```mermaid
flowchart LR
 A[Verify candidate hashes] --> B[Build isolated signed dummy app]
 B --> C[Explicit physical device]
 C --> D[MLS ABI and private file rejection checks]
 D --> E[Exact result and owned cleanup]
 classDef target fill:#dbeafe,color:#111827
 class A,B,C,D,E target
```

```sh
python3 scripts/prepare_apple_device_probe.py --candidate "$CANDIDATE" --team "$TEAM"
```

```sh
xcodebuild -project "$PREPARED/ChronoDeviceProbe.xcodeproj" \
  -scheme ChronoDeviceProbe -configuration Release \
  -destination "platform=iOS,id=$PHONE_A" \
  -derivedDataPath "$PREPARED/DerivedData" -allowProvisioningUpdates build
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode smoke
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode conversation
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode cross
```


## 相关文档

- [验证范围](VALIDATION.zh-Hans.md)

# Chrono Protocol

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | **简体中文** | [繁體中文](README.zh-Hant.md)

[文档目录](docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](README.md) · 2026-12-23

以Rust编写的跨平台端到端加密组件。消息通过OpenMLS使用MLS（RFC 9420），只用一个密码套件，其密钥交换为ML-KEM-768 + X25519混合方式；libsodium保护附件与可携带历史。不发明新的密码原语。接口包括C ABI、Swift/SPM、Android JNI/Java AAR与Web Worker/WASM。Rust crate名为`chrono-protocol-*`；C头文件与`st_mls_*`函数保留原有名称。

预发行版本，不推荐用于生产。未进行独立的外部密码审计；审计为可选，测试通过不等于审计。自有代码采用MIT许可，上游许可保持不变。不包含libsignal比较与pairwise ratchet实现。请先使用虚构会话，不要使用真实账户或密钥。

特性与限制：成员更新密钥后，MLS提供前向保密与入侵后安全。使用密封信封（`seal_envelope`）时，中继在不知道发送者的情况下投递；不使用则中继可见发送者。混合密钥交换旨在防止今天被记录的通信日后被量子计算机解密；密封信封使用同一混合KEM。签名仍为传统方式（Ed25519），消息加密使用AES-128-GCM（128位密钥，NIST第1类），Privacy Pass令牌使用传统盲RSA（仅用于授权）。代码点0x0010来自内置的OpenMLS补丁；若草案分配其他代码点，本版本将无法与遵循草案的实现互通。

构建固定Rust1.100.1，声明的最低版本仍为1.91。过去一次主机测量中，约100MB加密耗时0.590秒、解密0.558秒，加密进程峰值RSS为4.25MiB。这不是当前SDK或所有设备的性能保证，也不是竞品速度排名。

2026-10-30，SafeTap iOS Staging已切换至本地SPM候选包，在iOS26.5 Simulator上通过32项相关测试，跳过0项。同一SPM版SDK的smoke和密文中继也在两台iPhone上通过。此外，已从SafeTap正常Staging界面经实际服务器完成双向聊天，通过4项收发UI测试并确认接收显示、目标服务器密文及ACK。这不代表完整UI/Push/Files覆盖或生产采用完成。

2026-12-23：通过MLS工作组官方测试向量14项（16个文件，套件0x0001至0x0003），并在套件0x0010上与未修改的OpenMLS 0.10.0及mls-rs 0.58.2互通。还在主机上以提高的上限验证了1万人roster群组，受邀的9,999名成员全部完成加入、解密并得到相同密钥。0x0010没有官方向量；这不是安全性证明或审计。库与软件包的上限为1,000人。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

预发行且未推荐生产。外部审计可选／未实施，内部审查、缺陷修复、技术验收、依赖许可义务和私密报告渠道仍必要。源码公开与正式分发分别判定。

## 共用运行示例与图（原文）

```sh
python3 scripts/verify_extraction.py
python3 -m unittest discover -s scripts/tests -v
for crate in e2ee-protocol e2ee-ratchet-contract e2ee-mls e2ee-media; do
  cargo metadata --locked --offline --format-version 1 \
    --manifest-path "core/$crate/Cargo.toml" > /dev/null
done
```

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```


## 相关文档

- [学习示例](examples/README.zh-Hans.md)
- [使用与责任划分](docs/USAGE.zh-Hans.md)
- [许可证范围](LICENSE-SCOPE.zh-Hans.md)
- [基准测试与测量边界](docs/BENCHMARKS.zh-Hans.md)
- [软件包与分发签名](docs/PACKAGES.zh-Hans.md)
- [`PACKAGES.ja.md`](docs/PACKAGES.ja.md)
- [`SOURCE-MANIFEST.json`](provenance/SOURCE-MANIFEST.json)
- [架构与所有权](docs/ARCHITECTURE.zh-Hans.md)
- [集成Apple库](docs/APPLE-CANDIDATE.zh-Hans.md)
- [Android JNI契约](docs/ANDROID-BINDING.zh-Hans.md)
- [复现主机验证](docs/REPRODUCE-ACCEPTANCE.zh-Hans.md)
- [复现移动端验证](docs/REPRODUCE-MOBILE.zh-Hans.md)
- [`MLS-ALL-MEMBERS-20261223.json`](provenance/MLS-ALL-MEMBERS-20261223.json)
- [`MLS-EVIDENCE-1.38.1-20261224.json`](provenance/MLS-EVIDENCE-1.38.1-20261224.json)
- [验证范围](docs/VALIDATION.zh-Hans.md)
- [发布与生产准入条件](docs/RELEASE-GATES.zh-Hans.md)
- [目录与公开边界](docs/LAYOUT.zh-Hans.md)
- [安全政策](SECURITY.zh-Hans.md)
- [开发与贡献](CONTRIBUTING.zh-Hans.md)
- [发行审查政策](docs/RELEASE-REVIEW-POLICY.zh-Hans.md)
- [`LICENSE`](LICENSE)
- [`LICENSE.ja.md`](LICENSE.ja.md)
- [第三方依赖与通知](THIRD-PARTY.zh-Hans.md)
- [分发通知与源码提供](docs/DISTRIBUTION-NOTICES.zh-Hans.md)

# 使用与责任划分

<!-- doc-languages:start -->
[English](USAGE.md) | [日本語](USAGE.ja.md) | [Français](USAGE.fr.md) | [Español](USAGE.es.md) | [العربية](USAGE.ar.md) | **简体中文** | [繁體中文](USAGE.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](USAGE.md) · 2026-12-12

SDK提供MLS的KeyPackage/Welcome、绑定上下文的消息、认证附件流、历史编解码与分阶段恢复。不提供任意群组策略或完整服务器、Push、举报UI。Web支持Worker内MLS、最大10MiB的STMEDIA1附件和加密IndexedDB，尚无归档API。

UI读取并订阅按所有者隔离的本地数据库。worker产生临时结果，数据库校验预期revision并原子提交state/outbox/history后才能发送。接收时先验证解密，再保存state/dedup/history，之后更新UI和发送ACK。冲突后重新读取并计算。

同步原生操作不得在UI线程执行。遵守回调寿命与借用缓冲区约定，不从回调抛异常或重入原生代码。恢复暂存区在完成认证、模式验证及原子启用前必须不可见。

未使用的KeyPackage私钥不会自动删除，请用`inspect_key_packages`列出并用`discard_key_packages`删除。隐藏发送者时，用`sealed_key_rotate`、`sealed_key_verify`、`seal_envelope`、`open_envelope`把MLS消息装入信封；保留最多3个过去epoch的密钥，每个自变为过去起保留7天（按设备时钟）。每次写入状态的操作都会先删除较旧的，即使没有Commit；当前epoch永不删除。此规则之前写入的状态中的过去epoch会在下一次操作时删除。打开信封后，`wire_routing` 返回用于选择群组的未认证 binding，随后由 `receive_bound` 认证。`receive_bound` 应答中的 `epoch` 是处理后群组的当前epoch；在Commit之后读取过去epoch的信封时，它大于信封的epoch。`sealed_key_rotate`接收16字节的收件箱，并另外返回新的32字节访问密钥（`secret`，不保存）；身份密钥的签名同时覆盖收件箱、访问密钥和信封密钥，由`sealed_key_verify`一并验证。按发送者限制次数时，用`sealed_token_request`盲化1〜20个Privacy Pass令牌（RFC 9578的0x0002；发行者密钥最多2个，仅限2048位的SHA-384 RSASSA-PSS），再用`sealed_token_finalize`把发行者的盲签名变成已验证的令牌。盲化状态（`secret`）请保留在设备上直到finalize。用于举报：`send_bound`的正文带有发送者identity密钥的签名（含隐藏正文的commitment），`receive_bound`验证后返回`report_nonce`和`report_signature`。旧版本的接收者会拒绝这类消息。`send_bound_attachments`和`send_bound_control`不带标签，`receive_bound`也接受不带标签的文本；用信封接收文本的应用（中继服务器不保留投递记录）应隔离没有附件且没有`report_nonce`和`report_signature`的信封文本。信封密钥只保护外层：之后获得当前或保留的上一个信封私钥的人，可以打开该密钥使用期间截获的信封，并读取其中标明双方credential（即发送者）、会话、群组和消息ID的路由binding；正文仍需要MLS群组的秘密。若每30天轮换密钥，这个窗口最长约60天。

返回的状态使用紧凑编码；以前的JSON状态仍可读取。为避免读写所有会话，用`state_split`转换一次，把核心、KeyPackage库存与每个群组分别存为加密行；用容器（`STMLSPT1`）只传入核心与操作所需的部分，在同一事务中写入所有返回的部分并删除返回的群组ID；缺少部分时以失败关闭。单台设备最多可持有2,048个群组（1.39.0之前为256个）；整体状态在数百个群组后达到32 MiB上限。`group_inspect`（1.39.0）仅凭核心与该群组的部分读取一个双人群组的epoch与未决Commit。

自1.2.0起，状态中的OpenMLS值以二进制形式保存；1.2.0可读取旧版本写入的状态，但旧版本无法读取1.2.0写入的状态（其原生API返回status 8），切勿把状态交回旧版本的库。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

同步返回前保持输入缓冲，只释放原始完整result一次，不单独释放子缓冲。Swift／JVM／JS／GC管理副本不保证彻底清除。

附件预期digest、key、binding与长度来自认证manifest，不取自不可信文件。完整认证、FINAL、长度、EOF检查前不公开明文，取消／失败不输出部分结果。

native异常终止可能在目标的私有父目录留下含明文的`.st-e2ee-<32位小写hex>.partial`。随机stage名是SDK内部信息，不向宿主返回，不能逐文件对应journal行。清理必须对整个物理目录加排他屏障，阻止新操作，并确认所有owner、进程、扩展与worker在该目录的活跃操作均为0，保持排他直至清理完成；无法确认则推迟。不得扫描共享目录或仅凭文件名删除。最终目标与DB采纳的journal核对应单独执行。archive/roster ID是不透明逻辑标识，不可直接拼接为路径。Web Blob API不提供native清理接口。清理仅用unlink；禁止覆盖、截断或shred，因为stage可能通过硬链接与已发布目标共享inode。不跟随符号链接地确认普通文件类型，使用相对于持有的父目录FD的unlinkat，禁止递归删除。

## 共用运行示例与图（原文）

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```

```mermaid
sequenceDiagram
 participant UI
 participant DB as Owner-scoped local DB
 participant Worker as Native worker
 participant Relay as Authenticated relay
 UI->>DB: Read history and subscribe
 DB->>Worker: Current state + expected revision + bound operation
 Worker-->>DB: Provisional next state and ciphertext
 DB->>DB: Atomically CAS state + outbox + history
 DB-->>UI: Publish committed local change
 DB->>Relay: Deliver committed outbox item
 Relay-->>DB: Receive authenticated envelope
 DB->>Worker: Validate/decrypt using current state
 Worker-->>DB: Provisional result
 DB->>DB: Atomically CAS state + dedup + history
 DB-->>UI: Publish after commit
 DB->>Relay: ACK after durable acceptance
```


## 相关文档

- [架构与所有权](ARCHITECTURE.zh-Hans.md)
- [安全政策](../SECURITY.zh-Hans.md)
- [第三方依赖与通知](../THIRD-PARTY.zh-Hans.md)
- [复现主机验证](REPRODUCE-ACCEPTANCE.zh-Hans.md)
- [集成Apple库](APPLE-CANDIDATE.zh-Hans.md)
- [复现移动端验证](REPRODUCE-MOBILE.zh-Hans.md)
- [`apple_module_smoke.swift`](../tests/apple_module_smoke.swift)
- [`Conversation.swift`](../tests/apple-device/Conversation.swift)
- [Android JNI契约](ANDROID-BINDING.zh-Hans.md)
- [`NativeBridgeProbe.java`](../tests/android/jp/co/chrono/protocol/NativeBridgeProbe.java)
- [`safetap_mls.h`](../core/e2ee-mls/ffi/include/safetap_mls.h)
- [`safetap_e2ee_media.h`](../core/e2ee-media/include/safetap_e2ee_media.h)
- [`c_abi_smoke.c`](../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../tests/cpp_abi_smoke.cpp)
- [基准测试与测量边界](BENCHMARKS.zh-Hans.md)
- [发布与生产准入条件](RELEASE-GATES.zh-Hans.md)
- [软件包与分发签名](PACKAGES.zh-Hans.md)

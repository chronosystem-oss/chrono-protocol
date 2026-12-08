# Android JNI契约

<!-- doc-languages:start -->
[English](ANDROID-BINDING.md) | [日本語](ANDROID-BINDING.ja.md) | [Français](ANDROID-BINDING.fr.md) | [Español](ANDROID-BINDING.es.md) | [العربية](ANDROID-BINDING.ar.md) | **简体中文** | [繁體中文](ANDROID-BINDING.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](ANDROID-BINDING.md) · 2026-10-29

限定arm64-v8a／API 26，Java 17字节码。上限为metadata128MiB、state 32MiB、archive key 32B、文件key32B／binding 65B／digest 32B、history06输入256KiB。同步轮询AtomicBoolean取消，null表示不取消。清除JNI临时副本，但不保证JVM/GC副本清除。

Android的`/data/user/<current-user>`别名只解析固定祖先，非可信后缀仍用FD锚定no-follow检查。FIFO非阻塞打开后要求普通文件。manifest固定两个.so及SHA256，ELF LOAD须16KiB对齐。只安装新APK，成功后仅清理明确属于本次试验的对象。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

同步返回前保持输入缓冲，只释放原始完整result一次，不单独释放子缓冲。Swift／JVM／JS／GC管理副本不保证彻底清除。

native异常终止可能在目标的私有父目录留下含明文的`.st-e2ee-<32位小写hex>.partial`。随机stage名是SDK内部信息，不向宿主返回，不能逐文件对应journal行。清理必须对整个物理目录加排他屏障，阻止新操作，并确认所有owner、进程、扩展与worker在该目录的活跃操作均为0，保持排他直至清理完成；无法确认则推迟。不得扫描共享目录或仅凭文件名删除。最终目标与DB采纳的journal核对应单独执行。archive/roster ID是不透明逻辑标识，不可直接拼接为路径。Web Blob API不提供native清理接口。清理仅用unlink；禁止覆盖、截断或shred，因为stage可能通过硬链接与已发布目标共享inode。不跟随符号链接地确认普通文件类型，使用相对于持有的父目录FD的unlinkat，禁止递归删除。

## 共用运行示例与图（原文）

```mermaid
flowchart LR
    A[Native executable tests] --> B[Shell-owned private paths]
    B --> C[App sandbox unverified]
    classDef known fill:#d7f0de,color:#102a15
    classDef gap fill:#ffe1d5,color:#512512
    class A,B known
    class C gap
```

```mermaid
flowchart LR
    A[Hash-pinned two native libraries] --> B[Private AAR]
    B --> C[Fresh test-only APK consumes AAR]
    C --> D[Actual ART / JNI / app-private storage]
    D --> E[Result and exact-owned cleanup receipt]
    classDef measured fill:#d7f0de,color:#102a15
    class A,B,C,D,E measured
```


## 相关文档

- [软件包与分发签名](PACKAGES.zh-Hans.md)
- [使用与责任划分](USAGE.zh-Hans.md)

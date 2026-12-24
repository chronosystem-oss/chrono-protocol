# Chrono Protocol

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | **繁體中文**

[文件目錄](docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](README.md) · 2026-12-23

以Rust撰寫的跨平台端對端加密元件。訊息透過OpenMLS使用MLS（RFC 9420），只用一個密碼套件，其金鑰交換為ML-KEM-768 + X25519混合方式；libsodium保護附件與可攜帶歷史。不發明新的密碼原語。介面包括C ABI、Swift/SPM、Android JNI/Java AAR與Web Worker/WASM。Rust crate名為`chrono-protocol-*`；C標頭檔與`st_mls_*`函式保留原有名稱。

預發行版本，不推薦用於正式環境。未進行獨立的外部密碼稽核；稽核為選擇性，測試通過不等於稽核。自有程式碼採用MIT授權，上游授權維持不變。不包含libsignal比較與pairwise ratchet實作。請先使用虛構對話，不要使用真實帳號或金鑰。

特性與限制：成員更新金鑰後，MLS提供前向保密與入侵後安全。使用密封信封（`seal_envelope`）時，中繼在不知道寄件者的情況下傳遞；不使用則中繼可見寄件者。混合金鑰交換旨在防止今天被記錄的通訊日後遭量子電腦解密；密封信封使用同一混合KEM。簽章仍為傳統方式（Ed25519），訊息加密使用AES-128-GCM（128位元金鑰，NIST第1類），Privacy Pass權杖使用傳統盲RSA（僅用於授權）。代碼點0x0010來自內建的OpenMLS修補；若草案分配其他代碼點，本版本將無法與遵循草案的實作互通。

建置固定Rust1.100.1，宣告的最低版本仍為1.91。過去一次主機測量中，約100MB加密耗時0.590秒、解密0.558秒，加密程序峰值RSS為4.25MiB。這不是目前SDK或所有裝置的效能保證，也不是競品速度排名。

2026-10-30，SafeTap iOS Staging已切換至本機SPM候選套件，在iOS26.5 Simulator上通過32項相關測試，略過0項。同一SPM版SDK的smoke和密文中繼也在兩台iPhone上通過。此外，已從SafeTap正常Staging介面經實際伺服器完成雙向聊天，通過4項收發UI測試並確認接收顯示、目標伺服器密文及ACK。這不代表完整UI/Push/Files涵蓋或正式環境採用完成。

2026-12-23：通過MLS工作小組官方測試向量14項（16個檔案，套件0x0001至0x0003），並在套件0x0010上與未修改的OpenMLS 0.10.0及mls-rs 0.58.2互通。也在主機上以提高的上限驗證了1萬人roster群組，受邀的9,999名成員全部完成加入、解密並得到相同金鑰。0x0010沒有官方向量；這不是安全性證明或稽核。函式庫與套件的上限為1,000人。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

預發行且未推薦正式採用。外部稽核為選擇性／未實施，內部審查、缺陷修正、技術驗收、相依授權義務和私密回報管道仍必要。原始碼公開與正式散布分別判定。

## 共用執行範例與圖（原文）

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


## 相關文件

- [學習範例](examples/README.zh-Hant.md)
- [使用與責任劃分](docs/USAGE.zh-Hant.md)
- [授權範圍](LICENSE-SCOPE.zh-Hant.md)
- [基準測試與測量界限](docs/BENCHMARKS.zh-Hant.md)
- [套件與散布簽章](docs/PACKAGES.zh-Hant.md)
- [`PACKAGES.ja.md`](docs/PACKAGES.ja.md)
- [`SOURCE-MANIFEST.json`](provenance/SOURCE-MANIFEST.json)
- [架構與所有權](docs/ARCHITECTURE.zh-Hant.md)
- [整合Apple函式庫](docs/APPLE-CANDIDATE.zh-Hant.md)
- [Android JNI契約](docs/ANDROID-BINDING.zh-Hant.md)
- [重現主機驗證](docs/REPRODUCE-ACCEPTANCE.zh-Hant.md)
- [重現行動端驗證](docs/REPRODUCE-MOBILE.zh-Hant.md)
- [`MLS-ALL-MEMBERS-20261223.json`](provenance/MLS-ALL-MEMBERS-20261223.json)
- [`MLS-EVIDENCE-1.38.1-20261224.json`](provenance/MLS-EVIDENCE-1.38.1-20261224.json)
- [驗證範圍](docs/VALIDATION.zh-Hant.md)
- [發布與正式採用條件](docs/RELEASE-GATES.zh-Hant.md)
- [目錄與公開界限](docs/LAYOUT.zh-Hant.md)
- [安全政策](SECURITY.zh-Hant.md)
- [開發與貢獻](CONTRIBUTING.zh-Hant.md)
- [發行審查政策](docs/RELEASE-REVIEW-POLICY.zh-Hant.md)
- [`LICENSE`](LICENSE)
- [`LICENSE.ja.md`](LICENSE.ja.md)
- [第三方相依與通知](THIRD-PARTY.zh-Hant.md)
- [散布通知與原始碼提供](docs/DISTRIBUTION-NOTICES.zh-Hant.md)

# 發布準備步驟

<!-- doc-languages:start -->
[English](SETUP.md) | [日本語](SETUP.ja.md) | [Français](SETUP.fr.md) | [Español](SETUP.es.md) | [العربية](SETUP.ar.md) | [简体中文](SETUP.zh-Hans.md) | **繁體中文**

[文件目錄](../docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](SETUP.md) · 2026-12-08

目標儲存庫為`chronosystem-oss/chrono-protocol`，npm名稱為`@chronosystem-oss/chrono-protocol`。建立儲存庫並不代表已驗證維護者權限、私密弱點回報、npm/OIDC、Maven命名空間或正式簽章身分。公開需要擁有者另行明確決定。原始碼公開需要步驟1–3、步驟7的原始碼部分與步驟8；步驟4–6僅用於套件。弱點回報管道：先以私有方式建立儲存庫並檢查內容，切換為公開後立即透過儲存庫API啟用（也可在組織中為新公開儲存庫預設啟用），公開後檢查設定並提交測試回報，之後再宣布。

從擷取原始碼建立新的公開歷史，不能推送私有Git歷史。完善2FA、備援維護者、公鑰固定、輪替／撤銷。5個工作日內確認收件是2026-12-08核准的目標，不是SLA。`prepare_release.py`僅產生本機審閱物，不push、簽章或發布。檢查SPM根manifest及實際總和檢查，正式簽章後重新產生。公開的commit同時更新RELEASE-GATES與`release/targets.json`。

## 必要契約與注意事項

預發行且未推薦正式採用。外部稽核為選擇性／未實施，內部審查、缺陷修正、技術驗收、相依授權義務和私密回報管道仍必要。原始碼公開與正式散布分別判定。

驗證預期版本與精確檔案清單，透過獨立於產物的可信管道固定公鑰。checksum與發布者簽章不同；一次性／ad-hoc簽章不是正式簽章。不將私鑰、憑證或token加入原始碼。

## 共用執行範例與圖（原文）

```sh
python3 scripts/prepare_release.py --version 1.0.0-rc.1
```


## 相關文件

- [發布與正式採用條件](../docs/RELEASE-GATES.zh-Hant.md)

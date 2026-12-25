---
name: water-law-prompt
description: 違反水利法裁罰案例 AI Prompt 產生器（Rust axum 本機服務）。當使用者要整理違反水利法案件事實、產製供 AI 網路搜尋研究相似裁罰案例的 Prompt、或將研究結果匯出 Word/PDF 報告時使用。Water Act violation penalty-case AI prompt generator; use to organize case facts, build a research prompt for similar penalty cases, and export reports.
---

# 違反水利法裁罰案例 AI Prompt 產生器 / Water Act Penalty-Case AI Prompt Generator

創作者 / Creator: HHHuang · MIT License · 預設埠 / Default port: `8897`

## 用途 / Purpose

協助承辦人整理違反水利法案件事實（分頁表單：案件基本資料、違反法規、違規
規模與結果、責任與裁罰情狀、補充事實與證據），產製內建禁止捏造、個資保護、
查證要求等強制規則的研究 Prompt（一鍵複製或下載 TXT），貼上 AI 研究結果後
匯出 Word（.doc）/PDF 報告。Rust axum 單一服務，前端內嵌 binary，表單自動
存檔於本機 `data/state.json`。Prompt 產製與報告匯出在前端執行，後端沒有
AI、搜尋或 Prompt 產生 API。

## 重要聲明 / Important notice

本工具僅協助整理事實與產製研究 Prompt；**AI 輸出須經承辦人客觀專業判斷與
查證，不得作為行政處分之唯一依據**，不得取代主管機關依法調查、證據認定、
法規適用及最終行政裁量。請勿輸入姓名、身分證字號、電話、地址等個資，案件
文件應先去識別化；機密公文與未公開資訊不得提供予生成式 AI。AI 產出之案例、
金額、日期、案號與網址均須回溯官方來源核實，查無資料應標示未查得。

## 安裝與啟動 / Install & run

本 repo 目前**沒有 GitHub Release binary**，請由原始碼建置：

```sh
git clone https://github.com/thorughbred78ai-svg/water-law-prompt.git
cd water-law-prompt
cargo run --release
# 開啟 http://127.0.0.1:8897
```

環境變數：`BIND_ADDR`（預設 `127.0.0.1:8897`）、`DATA_DIR`（預設 `data`）、
`IDLE_TIMEOUT_SECS`（預設 600，閒置自動退出；`0` 停用）。支援 systemd
socket activation（見 repo `systemd/`）。

## API 端點 / Endpoints

完整說明見 [docs/API.md](docs/API.md)。後端只有表單狀態的整份讀寫；
agent 修改欄位時須先 GET、保留未知欄位、合併後再 PUT。

| 方法 | 路徑 | 說明 |
|---|---|---|
| GET | `/` | 內嵌前端頁面 |
| GET | `/api/health` | `{"status":"ok","service":"water-law-prompt"}` |
| GET | `/api/state` | 整份表單狀態 JSON；尚無資料回 `404` |
| PUT | `/api/state` | 整份寫入（須含 `fields` 物件，上限 10MB） |
| DELETE | `/api/state` | 清除狀態檔 |

```sh
curl http://127.0.0.1:8897/api/health
curl http://127.0.0.1:8897/api/state
# 警告：以下會以空表單覆蓋現有資料，執行前必須先備份並經使用者確認
curl -X PUT -H 'Content-Type: application/json' \
  -d '{"fields":{}}' http://127.0.0.1:8897/api/state
curl -X DELETE http://127.0.0.1:8897/api/state
```

## 輸入與輸出 / Inputs & outputs

- 輸入：瀏覽器表單欄位（去識別化後的案件事實），或整份狀態 JSON
  （`fields` 物件為必要結構，其餘由前端定義）。
- 輸出：研究 Prompt（複製/TXT 下載）、Word/PDF 報告（前端產生）；
  表單狀態存 `data/state.json`（原子寫入）。

## 限制與安全 / Limits & safety

- 綁定 `127.0.0.1`、**無登入驗證**；切勿改綁對外位址或直接暴露到區域
  網路/網際網路。
- PUT 為整份覆蓋、DELETE 為清除：執行前**必須先取得使用者明確確認**，
  並先 GET 備份。單檔上限 10MB。
- 表單內容可能含案件事實：讀取/呈現時遮罩個資，不得把未去識別化內容
  送往外部 AI 服務或寫入 log/版控。

## English summary

Local Rust/axum tool on `127.0.0.1:8897` that organizes Water Act violation
case facts into a research prompt (with anti-fabrication, privacy, and
source-verification rules) for finding similar penalty cases, then exports
Word/PDF reports. No release binary; build with `cargo run --release`.
Prompt generation and export run in the frontend — the backend API is only
whole-form state (`GET/PUT/DELETE /api/state`, requiring a `fields`
object). Loopback-only, no login; de-identify case data, confirm before
overwriting or clearing, and never treat AI output as the sole basis for an
administrative disposition.

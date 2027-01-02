# Taiwan Water Law Prompt — Draft penalty-case prompts from real patterns

> **Maintenance status: frozen / 維護狀態：凍結。** No new features; security/dependency fixes only. For active development see [taiwan-ai-knowledge-base](https://github.com/thorughbred78ai-svg/taiwan-ai-knowledge-base) (Taiwan AI knowledge base). 本專案已凍結新功能，僅修安全與依賴問題；現役開發請見 [taiwan-ai-knowledge-base](https://github.com/thorughbred78ai-svg/taiwan-ai-knowledge-base)。


> **Pain point:** Drafting Water Act penalty cases from scratch is slow. This generates structured AI prompts from penalty-case patterns.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/water-law-prompt && cd water-law-prompt && cargo run --release → http://127.0.0.1:8897`

![Screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 違反水利法裁罰案例 AI Prompt 產生器

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

創作者：HHHuang

協助承辦人整理違反水利法案件事實，產製供 AI 網路搜尋研究相似裁罰案例的 Prompt，並將研究結果匯出報告。Rust axum 單一服務，前端內嵌於 binary，表單自動存檔於本機後端。

### 功能

- 分頁表單：案件基本資料、違反法規資料、違規規模與結果、責任與裁罰情狀、補充事實與證據
- AI 網路搜尋設定：優先政府官方網站、搜尋裁罰處分書／法院裁判／政府公報／水利署河川分署、相似案例數量、Prompt 版本
- 產製 GPT 研究 Prompt（內建禁止捏造、個資保護、查證要求等強制規則），一鍵複製或下載 TXT
- 貼上 GPT 研究結果後匯出報告：Word（.doc）、PDF（列印視窗）
- 表單自動存檔：欄位變更自動存至本機 `data/state.json`，重新開啟自動還原
- 繁體中文 / English 即時切換（右下角按鈕，偏好存於 localStorage；介面文字、選項、placeholder、狀態與錯誤/確認訊息隨切換重繪，儲存的欄位值不變；產生的 Prompt 與匯出報告內容、示範案例欄位值保留原文）

### 重要聲明（政府生成式 AI 使用原則）

- 本工具僅協助整理事實與產製研究 Prompt，**AI 輸出須經承辦人客觀專業判斷與查證，不得作為行政處分之唯一依據**，亦不得取代主管機關依法調查、證據認定、法規適用及最終行政裁量。
- 請勿輸入姓名、身分證字號、電話、地址等個人資料；案件文件應先去識別化。機密公文與未公開資訊不得提供予生成式 AI。
- AI 產出之案例、金額、日期、案號與網址均須回溯官方來源核實，查無資料應標示未查得，不得推測。

### 架構

- Rust + axum 單一 binary，前端 `src/index.html` 以 `include_str!` 內嵌
- 綁定 `127.0.0.1:8897`（可用 `BIND_ADDR` 覆寫），僅本機存取、無登入驗證
- API：`GET /api/health`、`GET/PUT/DELETE /api/state`（表單狀態 JSON，原子寫入，單檔上限 10MB，結構驗證須含 `fields` 物件）
- 資料存於 `data/`（可用 `DATA_DIR` 覆寫），不進版控

### Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/status`、`/subscribe` 指令查詢與訂閱推播（去重）。token 只走 `TELEGRAM_BOT_TOKEN` 環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

### 建置與執行

```bash
cargo build --release
./target/release/water-law-prompt
# 開啟 http://127.0.0.1:8897
```

systemd user service 範例：

```ini
[Unit]
Description=water-law-prompt
After=network.target

[Service]
WorkingDirectory=%h/projects/water-law-prompt
ExecStart=%h/projects/water-law-prompt/target/release/water-law-prompt
Environment=IDLE_TIMEOUT_SECS=600
Restart=on-failure

[Install]
WantedBy=default.target
```

### systemd socket activation（閒置自動停）

systemd user unit 範本見 `systemd/water-law-prompt.service` 與
`systemd/water-law-prompt.socket`。平時只有 socket 在監聽 `127.0.0.1:8897`，
第一個連線進來才啟動服務（systemd 以 fd 3 傳入 listening socket，程式偵測
`LISTEN_FDS` 後接手，無額外依賴）；閒置 `IDLE_TIMEOUT_SECS` 秒（service 預設
600）無請求，程序以 exit 0 自動退出釋放資源（`Restart=on-failure` 不會重啟），
下次連線再由 socket 喚醒（本機實測首次喚醒約 15ms）。

```bash
cp systemd/water-law-prompt.service systemd/water-law-prompt.socket ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user disable --now water-law-prompt.service   # 不要 enable service 本身
systemctl --user enable --now water-law-prompt.socket
curl http://127.0.0.1:8897/api/health          # 觸發喚醒
```

- `IDLE_TIMEOUT_SECS=0` 可停用閒置退出；直接執行 binary（無 `LISTEN_FDS`）時
  仍自行 bind `BIND_ADDR`（預設 `127.0.0.1:8897`），行為不變。
- 若要改回常駐：先 `systemctl --user disable --now water-law-prompt.socket`，
  再 enable service，避免 socket 與服務同時 bind 同一 port。

### 授權

MIT License，Copyright (c) 2026 HHHuang。頁首機關標誌已移除，本 repo 不含機關標誌，MIT 授權不及於任何商標。法規條文著作權歸原主管機關，本工具僅供查詢與研究輔助，裁罰判斷以最新法規與主管機關認定為準。

### 記憶體分配器

全域分配器採 [mimalloc](https://github.com/microsoft/mimalloc)（feature `mimalloc`，預設啟用）；以 `cargo build --release --no-default-features` 可改回系統分配器。小型服務建議設定環境變數 `MIMALLOC_ARENA_EAGER_COMMIT=0` 降低閒置 RSS。

## English

Creator: HHHuang

Helps case officers organize the facts of Water Act violation cases, generate a Prompt for AI web-search research on similar penalty cases, and export the research results as a report. A single Rust axum service with the frontend embedded in the binary; the form auto-saves to the local backend.

### Features

- Tabbed form: basic case information, violated-regulation information, violation scale and consequences, responsibility and penalty circumstances, supplementary facts and evidence
- AI web-search settings: prioritize official government websites; search penalty disposition documents / court judgments / government gazettes / Water Resources Agency river management offices; number of similar cases; Prompt version
- Generate a GPT research Prompt (with built-in mandatory rules such as no fabrication, personal-data protection, and verification requirements); copy with one click or download as TXT
- After pasting GPT research results, export a report: Word (.doc), PDF (print window)
- Form auto-save: field changes auto-save to local `data/state.json` and auto-restore on reopening
- Traditional Chinese / English instant toggle (button at bottom right; preference stored in localStorage; interface text, options, placeholders, status and error/confirmation messages redraw on switching, stored field values unchanged; the generated Prompt and exported report content, and demo-case field values, remain in the original language)

### Important notice (government generative AI use principles)

- This tool only helps organize facts and generate research Prompts. **AI output must undergo the case officer's objective professional judgment and verification and must not be the sole basis for an administrative disposition**, nor replace the competent authority's lawful investigation, evidence determination, application of law, and final administrative discretion.
- Do not enter personal data such as names, ID numbers, phone numbers, or addresses; case documents should be de-identified first. Confidential official documents and non-public information must not be provided to generative AI.
- Cases, amounts, dates, case numbers and URLs produced by AI must all be traced back to official sources for verification; where no data is found, mark it as not found and do not speculate.

### Architecture

- Rust + axum single binary; the frontend `src/index.html` is embedded with `include_str!`
- Binds `127.0.0.1:8897` (overridable with `BIND_ADDR`), local access only, no login authentication
- API: `GET /api/health`, `GET/PUT/DELETE /api/state` (form-state JSON, atomic writes, 10MB single-file limit, structure validation requiring a `fields` object)
- Data stored in `data/` (overridable with `DATA_DIR`), not under version control

### Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/status`, `/subscribe` queries plus deduplicated subscription pushes. Token via `TELEGRAM_BOT_TOKEN` environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

### Build and run

```bash
cargo build --release
./target/release/water-law-prompt
# Open http://127.0.0.1:8897
```

Example systemd user service:

```ini
[Unit]
Description=water-law-prompt
After=network.target

[Service]
WorkingDirectory=%h/projects/water-law-prompt
ExecStart=%h/projects/water-law-prompt/target/release/water-law-prompt
Environment=IDLE_TIMEOUT_SECS=600
Restart=on-failure

[Install]
WantedBy=default.target
```

### systemd socket activation (idle auto-stop)

systemd user unit templates are in `systemd/water-law-prompt.service` and
`systemd/water-law-prompt.socket`. Normally only the socket listens on `127.0.0.1:8897`;
the service starts on the first connection (systemd passes the listening socket
as fd 3; the program detects `LISTEN_FDS` and takes over, with no extra
dependencies); after `IDLE_TIMEOUT_SECS` seconds (service default 600) with no
requests, the process exits with exit 0 to release resources (`Restart=on-failure`
does not restart it), and the next connection wakes it via the socket (measured
first wake-up about 15ms locally).

```bash
cp systemd/water-law-prompt.service systemd/water-law-prompt.socket ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user disable --now water-law-prompt.service   # do not enable the service itself
systemctl --user enable --now water-law-prompt.socket
curl http://127.0.0.1:8897/api/health          # trigger wake-up
```

- `IDLE_TIMEOUT_SECS=0` disables idle exit; when running the binary directly
  (without `LISTEN_FDS`) it still binds `BIND_ADDR` itself (default `127.0.0.1:8897`), unchanged.
- To return to always-on: first `systemctl --user disable --now water-law-prompt.socket`,
  then enable the service, to avoid the socket and service binding the same port.

### License

MIT License, Copyright (c) 2026 HHHuang. The header agency logo has been removed; this repo contains no agency logo, and the MIT license does not extend to any trademark. Copyright in statutory text belongs to the original competent authority; this tool is only a search and research aid, and penalty judgments are subject to the latest regulations and the competent authority's determination.

### Memory allocator

The global allocator is [mimalloc](https://github.com/microsoft/mimalloc) (feature `mimalloc`, enabled by default); build with `cargo build --release --no-default-features` to return to the system allocator. For small services, setting the environment variable `MIMALLOC_ARENA_EAGER_COMMIT=0` is recommended to reduce idle RSS.

## AI Agent / Skill / MCP

**繁體中文：** 本 repo 附 [SKILL.md](SKILL.md)（供 AI agent 判斷何時使用本工具、
如何啟動與呼叫）、[docs/API.md](docs/API.md)（依實際路由盤點的 HTTP API）與
[mcp/README.md](mcp/README.md)（**未內建 MCP server**，僅提供建議 tool 映射與
HTTP-to-MCP wrapper 設定範例）。服務預設綁定 `127.0.0.1:8897`、無登入驗證，
請勿直接暴露到區域網路或網際網路；寫入/刪除類操作應先經使用者確認。

**English:** This repo includes [SKILL.md](SKILL.md) (when an AI agent should
use this tool, how to start and call it), [docs/API.md](docs/API.md) (the
HTTP API as inventoried from the actual routes), and
[mcp/README.md](mcp/README.md) (**no MCP server is bundled** — only a
suggested tool mapping and an HTTP-to-MCP wrapper configuration example).
The service binds `127.0.0.1:8897` by default with no login authentication;
do not expose it directly to a LAN or the internet, and confirm with the user
before any write/delete operation.

<!-- related-projects -->
## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）

---

## Offline behaviour / 離線行為

- 繁體中文：提示詞組裝與本機儲存不需網路；頁面上的外部 AI 服務連結（如 ChatGPT）需連網才能開啟，斷網時僅該連結不可用。
- English: Prompt assembly and local storage need no network; external AI-service links on the page (e.g. ChatGPT) require connectivity, and only those links are unavailable offline.

## Batch A flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套非 GIS 圖台，PMTiles 不適用，明示 cannot_judge。
- 離線行為：本機服務（127.0.0.1:8897）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png 存在，但為改版前擷取、本批未重拍，日夜主題外觀以實機為準（缺口如實）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。

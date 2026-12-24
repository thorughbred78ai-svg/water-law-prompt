# 違反水利法裁罰案例 AI Prompt 產生器

創作者：HHHuang

協助承辦人整理違反水利法案件事實，產製供 AI 網路搜尋研究相似裁罰案例的 Prompt，並將研究結果匯出報告。Rust axum 單一服務，前端內嵌於 binary，表單自動存檔於本機後端。

## 功能

- 分頁表單：案件基本資料、違反法規資料、違規規模與結果、責任與裁罰情狀、補充事實與證據
- AI 網路搜尋設定：優先政府官方網站、搜尋裁罰處分書／法院裁判／政府公報／水利署河川分署、相似案例數量、Prompt 版本
- 產製 GPT 研究 Prompt（內建禁止捏造、個資保護、查證要求等強制規則），一鍵複製或下載 TXT
- 貼上 GPT 研究結果後匯出報告：Word（.doc）、PDF（列印視窗）
- 表單自動存檔：欄位變更自動存至本機 `data/state.json`，重新開啟自動還原

## 重要聲明（政府生成式 AI 使用原則）

- 本工具僅協助整理事實與產製研究 Prompt，**AI 輸出須經承辦人客觀專業判斷與查證，不得作為行政處分之唯一依據**，亦不得取代主管機關依法調查、證據認定、法規適用及最終行政裁量。
- 請勿輸入姓名、身分證字號、電話、地址等個人資料；案件文件應先去識別化。機密公文與未公開資訊不得提供予生成式 AI。
- AI 產出之案例、金額、日期、案號與網址均須回溯官方來源核實，查無資料應標示未查得，不得推測。

## 架構

- Rust + axum 單一 binary，前端 `src/index.html` 以 `include_str!` 內嵌
- 綁定 `127.0.0.1:8897`（可用 `BIND_ADDR` 覆寫），僅本機存取、無登入驗證
- API：`GET /api/health`、`GET/PUT/DELETE /api/state`（表單狀態 JSON，原子寫入，單檔上限 10MB，結構驗證須含 `fields` 物件）
- 資料存於 `data/`（可用 `DATA_DIR` 覆寫），不進版控

## 建置與執行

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
Restart=on-failure

[Install]
WantedBy=default.target
```

## 授權

MIT License，Copyright (c) 2026 HHHuang。頁首機關標誌已移除，本 repo 不含機關標誌，MIT 授權不及於任何商標。法規條文著作權歸原主管機關，本工具僅供查詢與研究輔助，裁罰判斷以最新法規與主管機關認定為準。

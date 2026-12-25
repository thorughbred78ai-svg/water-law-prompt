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
Environment=IDLE_TIMEOUT_SECS=600
Restart=on-failure

[Install]
WantedBy=default.target
```

## systemd socket activation（閒置自動停）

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

## 授權

MIT License，Copyright (c) 2026 HHHuang。頁首機關標誌已移除，本 repo 不含機關標誌，MIT 授權不及於任何商標。法規條文著作權歸原主管機關，本工具僅供查詢與研究輔助，裁罰判斷以最新法規與主管機關認定為準。

## 記憶體分配器

全域分配器採 [mimalloc](https://github.com/microsoft/mimalloc)（feature `mimalloc`，預設啟用）；以 `cargo build --release --no-default-features` 可改回系統分配器。小型服務建議設定環境變數 `MIMALLOC_ARENA_EAGER_COMMIT=0` 降低閒置 RSS。

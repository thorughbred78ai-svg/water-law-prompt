# API 說明 / API Reference — water-law-prompt

依 `src/main.rs` 實際路由盤點（axum）。預設綁定 `127.0.0.1:8897`
（`BIND_ADDR` 可覆寫），無登入驗證。狀態存於 `$DATA_DIR/state.json`
（預設 `data/state.json`）。閒置 `IDLE_TIMEOUT_SECS` 秒（預設 600）後程序
自動退出，systemd socket activation 下由下次連線喚醒。
Prompt 產製、AI 搜尋與報告匯出皆在前端，後端無此類 API。

## 端點 / Endpoints

| 方法 | 路徑 | 說明 | 回應 |
|---|---|---|---|
| GET | `/` | 內嵌前端頁面 | HTML |
| GET | `/api/health` | 健康檢查 | `{"status":"ok","service":"water-law-prompt"}` |
| GET | `/api/state` | 讀取整份表單狀態 | `200` 狀態 JSON；尚無資料 `404 {"error":"no state"}` |
| PUT | `/api/state` | 整份寫入狀態（原子寫入） | `200 {"status":"saved","bytes":N}` |
| DELETE | `/api/state` | 刪除狀態檔 | `200 {"status":"cleared"}` |

未定義路徑/方法由 axum 回 `404`/`405`。

## PUT /api/state 驗證 / Validation

- 本文上限 10MB，超過回 `413 {"error":"too large"}`。
- 本文須為合法 JSON，否則 `400 {"error":"invalid json"}`。
- 須含 `fields` 物件，否則 `400 {"error":"missing fields"}`。其餘欄位
  不驗證、原樣保存，結構由前端定義；agent 應先 GET、保留未知欄位再
  合併寫回。
- 寫入失敗回 `500 {"error":"write failed"}`。

## 範例 / Examples

```sh
curl http://127.0.0.1:8897/api/health
curl http://127.0.0.1:8897/api/state -o state-backup.json
# 警告：整份覆蓋。先備份、經使用者確認後才執行
curl -X PUT -H 'Content-Type: application/json' \
  --data-binary @state-backup.json http://127.0.0.1:8897/api/state
curl -X DELETE http://127.0.0.1:8897/api/state
```

English: axum service on `127.0.0.1:8897` (override with `BIND_ADDR`), no
login. The API is exactly the table above: health plus whole-form state
`GET/PUT/DELETE /api/state`; PUT requires a `fields` object and is capped
at 10MB. There is no backend prompt-generation, AI, or search API. Case
data must be de-identified; back up and confirm before overwriting or
deleting state.

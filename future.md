## 定位
- 自架個人資訊／關係管理平台（統一聯絡人、人脈、重要日期、財務往來、人情往來）
- 單用戶自用；家庭／多用戶之後再議
- 手機 App：Android 先行（Kotlin + KMP + Compose Multiplatform）；冇 Mac，iOS 之後
- 不使用 Nametag 後端，只作功能參考
- 專案名稱：MateTally（GitHub：jophy0210/MateTally）

## 1. 核心（必要）
- 帳號：email＋密碼、access／refresh token、裝置 session 管理
- OAuth2 支援：OAuth2／OIDC 登入（外部 IdP，如 Pocket ID）
- 人物：姓名、別名、備註、相片、生日、公司／職位
- 聯絡方式：多個電話、email、地址、URL、社交／即時通訊 handle
- 關係：自訂關係類型（含反義）、人物雙向關係
- 群組：自訂顏色、成員管理
- 重要日期：生日、紀念日、自訂；可重複；提醒提前日
- 相片：上傳、顯示、快取
- 搜尋：模糊搜尋（人名、電話、備註）
- 同步：delta sync（cursor、刪除 tombstone）
- API：REST + OpenAPI、API token

## 2. 通訊捷徑（App 前端）
- 撥號：點電話號碼開 Android 撥號器（tel:／ACTION_DIAL）
- WhatsApp：用電話號碼開 WhatsApp 對話（wa.me）
- Instagram：可點 IG 連結（之後）
- 其它social media 

## 3. 聯絡人欠債
- 對象：每個聯絡人
- 方向：我借出（對方欠我）／我借入（我欠對方）
- 金額＋貨幣（預設 USD，可設定）
- 日期：借貸日、到期日（可選）
- 原因：文字備註
- 還款：可多次部分還款（日期、金額），自動計剩餘餘額
- 狀態：未還清／已還清
- 總覽：每人淨額（欠我／我欠）；全局總借出、總借入、淨額
- 提醒：到期或未還提醒（可選）

## 4. 小氣簿（人情／恩怨帳）
- 每人一條 timeline
- 事件欄位：日期、描述、類型（人情＋／仇怨－／其他）、分數（＋／－）、標籤
- 標籤例子：請食飯、幫手、遲到、借東西唔還、講壞話
- 統計：每人小計（人情分／仇怨分）、事件數
- 全局：可睇排行或總覽（可選）
- 篩選：按人、標籤、日期
- 私隱：只有自己睇
- 待定：分數用 ±1 定 1–5；人情與仇怨可否互相抵銷

## 5. 其他功能（之後）
- 日記（連結多個人、時間軸）
- 自訂欄位（文字／數字／是-否／選項）
- 垃圾桶（軟刪除、還原）
- 重複偵測與合併
- 月曆、關係網絡圖
- 匯入／匯出（vCard、JSON）
- 通知與提醒（ntfy／email）
- Immich 整合（人物相片、生日）
- 語言：中英文（繁體／簡體待定）
- 深色／淺色主題

## 6. 同步、離線與衝突
- 本地快取：手機 App 儲存本地資料副本
- 同步：delta sync；離線期間改動在重連時推送
- 衝突政策：可選——伺服器優先／客戶端優先／逐個問
- 情境：手機斷線時改資料 → 重開 App → 同 server 版本唔同 → 按政策處理

## 7. 唔做（初版）
- CardDAV
- 地圖／geocode
- billing／SaaS
- PWA
- 多用戶分享

## 8. 未定
1. 介面語言：繁體中文／簡體中文／兩者？
2. 貨幣預設：HKD？
3. 小氣簿：±1 定 1–5 分？人情同仇怨可否抵銷？
4. 要唔要家庭／多用戶共用？
5. ~~後端語言：Kotlin（Ktor）／Go／其他？~~ 已定 Rust（2026-12-28）
6. 通知：要唔要（ntfy／email）？

## 9. 架構（2026-12-28 討論紀錄；大致方向）

- server-first：伺服器（Rust + PostgreSQL）＝資料權威；本地（App）只作快取、離線緩衝、備份參考。
- 部署／備份基建暫時唔談；但設計要考慮「如何匯出備份」（格式、版本、匯入驗證）。
- 後端：Rust（axum、sqlx、utoipa、rmcp）；OAuth2／OIDC 登入（可配 Pocket ID）。
- 手機：Kotlin Multiplatform + Compose Multiplatform（Android 先行）。Web 技術未定（CMP Web 或 TypeScript）。
- 插件＝vertical slice（server＋web＋mobile）；編譯期 module，唔做 runtime 動態載入；core 唔依賴插件。
- 同步：UUIDv7 id；server base_version 樂觀鎖；離線只記有改欄位、同欄合併（A→C）；tombstone；同欄衝突才問用戶（見 nametag #535 留言）。
- MCP：同 server 共用 service 層，出 typed tools；唔建議畀 AI raw SQL。

資料夾（大致定案，細節逐個部份再定）：

```
MateTally/
├─ core/        # model、db、repository、api、auth、sync、backup、mcp
├─ plugins/     # debts、petty-ledger、diary、custom-fields…
├─ server/      # Rust binary：組裝 core＋plugins
├─ apps/        # web、androidApp
├─ shared/      # KMP 共用：API client、cache、outbox
├─ contracts/   # OpenAPI／JSON Schema
├─ docs/
└─ .github/
```

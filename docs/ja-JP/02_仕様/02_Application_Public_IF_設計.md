<!--
HLDocS:LLM-MANAGED
doc_id: doc-20261006-kairi-application-public-if-design
lang: ja-JP
canonical_title: Application-level Public I/F 設計
document_type: spec
canonical_document: true
-->

[目次](../目次.md) > 仕様 > Application / Project > Application-level Public I/F設計

# 第2章 Application-level Public I/F 設計

## 1. 目的

Kairi 機能仕様 第2章を Consumer Application から単独で利用可能な境界にするため、現行実装で不足している Application-level Public I/F を確定する。

対象は次の4項目である。

1. Menu / Command
2. Status
3. Application lifecycle Event
4. Project lifecycle Event

Workspace / Panel 固有 I/F は第3章以降で扱う。

## 2. Menu / Command

### 2.1 Command

Consumer が実行可能な操作を Command として登録する。

初期 I/F は次を必要とする。

- stable Command ID
- 表示 label
- optional shortcut 表示
- enabled state
- execution callback

Command ID は Application 内で一意とする。

### 2.2 Menu

Menu は Command の表示場所を定義する。

初期実装では次を許可する。

- Kairi 標準 File / Help Menu への Consumer Command 追加
- Consumer 独自 top-level Menu の追加

Kairi 標準 Project Command 自体の置換は第2章の初期 I/F では許可しない。

### 2.3 責務

Kairi:
- Menu rendering
- enabled state の反映
- Command dispatch

Consumer:
- Command の意味
- Command callback 内の Application 固有処理

## 3. Status

Status は Application 全体から確認できる軽量な状態表示とする。

初期 I/F は次を持つ。

- stable Status ID
- label
- value
- visibility

Status は通知履歴やログの代替ではない。長時間保持する Application state の簡易表示を対象とする。

Consumer は登録済み Status item の value / visibility を更新できる必要がある。

## 4. Application lifecycle Event

初期 Event は次とする。

- `Starting`
- `Started`
- `CloseRequested`
- `Closing`

意味:

- Starting: Kairi host の起動処理開始
- Started: host 初期化完了後、UI loop が利用可能になった最初の時点
- CloseRequested: User / OS による終了要求を Kairi が処理するとき
- Closing: dirty Project 等の確認を通過し、終了を確定したとき

Event は通知であり、Consumer が Kairi の終了判定を上書きする veto I/F とはしない。

eframe lifecycle 上、厳密な発火位置は実装時に Reference へ記録する。

### 終了要求の共通化（ネイティブウィンドウ）

基本仕様 §2.6、§2.10、§2.15の実装として、ファイルメニューの終了、Alt+F4およびOSからのroot viewportの終了要求（ウィンドウの×等）を、FrameworkHost内の既存 `request_exit()` に統合する。Consumerの公開API、通知型、Dirty判定条件、確認画面は変更しない。対象はApplicationのroot viewportの正常な終了要求であり、浮動Panel等の個別ウィンドウを閉じる操作、OSによる強制終了・電源断は対象外とする。

- OSからの未許可の終了要求は、eframeが終了を実行する前に捕捉し `ViewportCommand::CancelClose` で保留する。既存の終了処理へ委譲する前に未保存通知を同期する。メニュー／ショートカットも同じ入口で同期する。GUIの描画に依存せず終了要求を受信可能なhost処理位置を選び、egui/eframeの固定version 0.34.3のAPIと動作を実装前に確認する。
- Projectなし、またはCleanなProjectの場合は確認なしで既存Close処理（Projectが存在する場合のみ）を完了し、終了を確定する。Dirty Projectの場合は既存 `project_close(false)` と `PendingDirtyAction::Exit` により確認待ちとする。破棄承認時は既存 `project_close(true)` を実行し、ProjectのClose成立後だけ終了を確定する。暗黙のSave/Openを行わない。
- PendingDirtyAction::Exitの確認待ち中の重複終了要求（同一frameにOSとAlt+F4が届く場合を含む）は、同じ要求として扱い、ダイアログ・終了処理・Application CloseRequestedの重複を発生させない。別のOpen/CloseのDirty確認またはOpen判断待ちが既に存在する場合は、既存の判断待ちを上書きせずその終了要求を受理せず取り消し、利用者が既存判断を完了してから改めて終了要求できるものとする。
- 終了確定時はhost内部に許可済み状態を設定し、`ApplicationEvent::Closing` と `ViewportCommand::Close` をそれぞれ1回だけ発行する。確定済みCloseに起因するroot viewport終了要求は再度の取消・確認・Event発行を行わず通過させる。既存PendingDirtyAction::Exitで確認待ちを表し、追加する状態は許可済み識別に必要な最小限とする。新しい復旧機構・タイマー・公開APIは不要。
- 確認取消は既存PendingDirtyActionを解除し、終了未許可の状態に戻す。旧Project/session/Registry/Watcher、全ownerのDirty、編集内容、保存ファイルを保持する。次の終了要求は新規要求として受理可能。終了未確定時にClosingを通知しない。
- Event順序は、受理した1回の終了要求につきApplication CloseRequested 1回、Projectがある場合は既存Project Close契約、Close成立時のProject Closed 1回、その後Application Closing 1回とする。取消時にはProject ClosedおよびApplication Closingを通知しない。既存ProjectEvent::CloseRequestedは確認前および承認後のClose処理で通知され得るため、その仕様・発行箇所は本修正では変更しない。

関連：[Application-level Public I/F テスト仕様](../04_テスト仕様/02_Application_Public_IF_テスト仕様.md) APP-EXIT-UT、[SAVE-RECOVERY 結合テスト仕様](../04_テスト仕様/SAVE-RECOVERY_結合テスト仕様.md) SR-UI-03-07。

## 5. Project lifecycle Event

初期 Event は次とする。

- `Created`
- `Opened`
- `Saved`
- `SavedAs`
- `CloseRequested`
- `Closed`

Project operation が失敗した場合、成功 Event は発火しない。

Open で User decision / recovery が必要な場合、`Opened` は `accept_open()` が成功した後に発火する。通常Openと同一Rootの開き直しを含め、Application側の`open_project_data()`成功およびFramework側のCurrent Project確定後に限って通知する。`Opened`は成功通知であり、Application dataの読み込み・確定を代行するcallbackではない。詳細は[Application / Project基本仕様](02_Application_Project.md) §2.9、§2.12に従う。

CloseRequested は dirty confirmation 前に通知できるが、Closed は実際に Project session が破棄された後だけ発火する。

## 6. Event payload

Project Event は少なくとも次の情報を Application が識別できる形にする。

- event kind
- Project root（保存済み Project の場合）
- Project name（取得可能な場合）

未保存 Project は Project root を持たない。

Application Event / Project Event とも callback 実行中に Kairi の内部可変 state を直接公開しない。

## 7. API配置

Public I/F は責務別 module に分離する。

```text
src/
├─ command.rs
├─ status.rs
├─ application_event.rs
└─ project_event.rs
```

`lib.rs` は Application builder からこれらを登録する入口を提供する。

---

[目次](../目次.md) > 仕様 > Application / Project > Application-level Public I/F設計

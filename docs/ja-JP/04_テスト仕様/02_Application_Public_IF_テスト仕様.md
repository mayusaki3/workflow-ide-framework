<!--
HLDocS:LLM-MANAGED
doc_id: doc-20261006-kairi-application-public-if-tests
lang: ja-JP
canonical_title: Application-level Public I/F テスト仕様
document_type: testspec
canonical_document: true
-->

[目次](../目次.md) > テスト仕様 > Application-level Public I/F

# Application-level Public I/F テスト仕様

## 対象

Kairi 機能仕様 第2章 Application / Project のうち、Menu / Command、Status、Application lifecycle Event、Project lifecycle Event の Public I/F。

## Command

| ID | 条件 | 期待結果 |
|---|---|---|
| CMD-01 | 一意なIDでCommand登録 | 登録成功 |
| CMD-02 | 同一IDを再登録 | 重複として拒否 |
| CMD-03 | enabled=true | dispatchでcallback実行 |
| CMD-04 | enabled=false | dispatchでcallback非実行 |

## Status

| ID | 条件 | 期待結果 |
|---|---|---|
| STS-01 | 一意なIDでStatus登録 | 登録成功 |
| STS-02 | 同一IDを再登録 | 重複として拒否 |
| STS-03 | value更新 | 対象itemのみ更新 |
| STS-04 | visibility更新 | 対象itemのみ更新 |
| STS-05 | 未登録ID更新 | not-foundを返す |

## Application Event

| ID | 条件 | 期待結果 |
|---|---|---|
| APP-EVT-01 | Starting発火 | callbackへStarting |
| APP-EVT-02 | Started発火 | callbackへStarted |
| APP-EVT-03 | Started処理を複数frame実行 | Startedは1回のみ |
| APP-EVT-04 | 終了要求 | CloseRequested |
| APP-EVT-05 | 終了確定 | Closing |

### 終了要求共通化の単体テスト（APP-EXIT-UT）

固定versionのegui/eframeへの接続箇所と、host内部の終了許可判定・既存Closeへの委譲を区別する。crate内部のテストで、実際の処理に使う判定とEvent/Close呼出境界を検証する。OS依存のroot viewport終了要求そのものは実機結合テストで確認し、mockだけで実機合格とはしない。検証用Public APIを追加しない。

| テスト番号 | 条件・操作 | 期待結果 |
|---|---|---|
| APP-EXIT-UT-01 | 終了未許可でroot viewport終了要求を受信（未受信の場合も個別評価） | 受信時は終了を保留して共通入口へ1回委譲。未受信時は何もしない。root以外の終了をApplication終了としない。 |
| APP-EXIT-UT-02 | Projectなし／Clean Projectありで終了要求（個別評価） | Dirty確認なし。Application CloseRequested 1回、Projectありの場合のみ既存CloseとClosed 1回、その後Closing/Close指示各1回、許可済み。 |
| APP-EXIT-UT-03 | metadata／Kairi管理状態／Application管理状態の各単独Dirty、Dirtyな未保存Project、未同期Application編集（個別評価） | 既存のDirty判定を使用。終了前に未保存通知を同期。確認待ち、Application CloseRequested 1回、Closing/Closed/Close指示なし、旧状態保持。 |
| APP-EXIT-UT-04 | ExitのDirty確認取消後、再度終了要求 | 取消時は未許可のまま、旧状態保持、Closing/Closed/Close指示なし。次回は新規要求として受理し再確認。 |
| APP-EXIT-UT-05 | ExitのDirty確認を承認 | 既存Close成立後にだけ許可済み。Closed 1回→Closing 1回→Close指示1回。暗黙の保存およびOpen確定なし。 |
| APP-EXIT-UT-06 | Exit確認待ちに同一または複数経路の終了要求（同一frameの重複および後続frameを個別評価） | 既存確認を保持し、Application CloseRequested増分0、二重Close/Closingなし。 |
| APP-EXIT-UT-07 | 許可済み状態でOS終了要求および共通入口の再要求（個別評価） | 許可済みOS要求を通過させる。CancelClose、再確認、再Close、追加Event/Close指示なし。 |
| APP-EXIT-UT-08 | Open/CloseのDirty確認またはOpen判断待ちの最中に終了要求（個別評価） | 終了を受理せず、既存判断待ちを置換しない。Closing/Closed/Close指示なし。既存判断の完了後に改めて終了要求可能。 |

Application CloseRequested／Closingの重複検証はApplication終了要求ごとに行う。既存ProjectEvent::CloseRequestedの発行契約は変更しない。変更した判定・遷移の全分岐および既存回帰を自動テストし、単体テストカバレッジ100%の条件を維持する。OSイベント受信、確認UI、Window終了、ファイル不変性の結合検証はSR-UI-03-07の再試験で行う。

テストコード対応：`src/application_exit_tests.rs` の `app_exit_ut_01_*`〜`app_exit_ut_08_*`（crate内部の `#[cfg(test)]` module）。egui 0.34.3のRawInput/ViewportEventとeframeのテストFrameを使用し、実際のFrameworkHost::App::logic、request_exit、project_shortcuts、既存project_dialogsを呼び出す。CancelClose/Closeのroot viewport command列、Application/Project Event列、Controller状態を確認する。未保存通知と3 owner Dirtyを独立に設定し、Close/Exit経路でのAdapter inspect/open/saveは呼出時に失敗するfixtureとする。確認・取消ボタンは既存UIの描画を用いてeguiへのポインタ入力で操作する。保存先の識別はメモリ上のProjectContextとして設定し、OSファイル、実Watcher、ネイティブウィンドウは生成しない。保存内容のSHA-256と実Watcher/OSイベントは結合テストで検証する。

## Project Event

| ID | 条件 | 期待結果 |
|---|---|---|
| PRJ-EVT-01 | New成功 | Created |
| PRJ-EVT-02 | 通常Open・同一RootのOpen成功（個別に評価） | ApplicationとFrameworkの確定後にOpened（1回） |
| PRJ-EVT-03 | Openがuser decision待ち・Dirty確認待ち・取消（個別に評価） | Openedなし、旧Projectを維持 |
| PRJ-EVT-04 | Dirty確認・Open decision受理後のOpen成功 | 確認承認時ではなくAdapterとFrameworkの確定後にOpened（1回） |
| PRJ-EVT-05 | Save成功 | Saved |
| PRJ-EVT-06 | Save As成功 | SavedAs |
| PRJ-EVT-07 | Close要求 | CloseRequested |
| PRJ-EVT-08 | Closeのdirty confirmation待ち・取消（個別に評価） | Closedなし |
| PRJ-EVT-09 | Close確定 | Closed |
| PRJ-EVT-10 | lifecycle operation失敗（Dirty確認承認後のOpen失敗、open_project_data失敗を含む。個別に評価） | 対応する成功Eventなし。Open失敗時は旧Projectを維持 |

## 完了条件

- 新規自動テストがすべて成功すること。
- 既存 Project / Resource 系テストに regression がないこと。
- `sample_minimum_application` が第2章の機能だけで構成可能であること。

---

[目次](../目次.md) > テスト仕様 > Application-level Public I/F

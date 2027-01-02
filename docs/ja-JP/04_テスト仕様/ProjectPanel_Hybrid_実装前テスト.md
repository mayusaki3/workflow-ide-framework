# Project Panel Hybrid 実装前テスト仕様

対象: Meridian合意済み Project Panel Public API（`docs/ja-JP/09_検討資料/ProjectPanel_Public_API_Meridian確認案.md`）。本実装前にケースを確定する。

| ID | 入力・操作 | 期待結果 |
|---|---|---|
| PP-HYB-001 | アプリ提供カテゴリ→Robot | 指定階層で表示 |
| PP-HYB-002 | Robotに登録済みURDFとMJCFを紐づける | 両ファイルが子として表示 |
| PP-HYB-003 | ファイルを持たないSysID | 論理リソースとして表示 |
| PP-HYB-004 | 1つのRegistry IDを複数ノードで参照 | ノードIDは別、Registry IDは共通 |
| PP-HYB-005 | 同じ表示名の論理ノードとファイル | 種別とIDが衝突しない |
| PP-HYB-006 | Missing / RootUnavailable | IDと参照を保持し、状態を区別 |
| PP-HYB-007 | Robotの表示名を変更 | 論理リソースIDとノードIDは不変 |
| PP-HYB-008 | Save/Open後にProvider再取得 | 永続IDと関連ファイルを復元 |
| PP-HYB-009 | 未登録ファイルがプロジェクト内に存在 | 自動的に登録済みノードへ変換しない |
| PP-HYB-010 | アプリ提供ツリーとFW設定 | FW設定は独立ルート |
| PP-HYB-011 | 同一Projectで連続invalidate | 取得要求を集約 |
| PP-HYB-012 | Project Close/Open/Save As | 古いProjectの通知・選択状態を引き継がない |
| PP-HYB-013 | Selected / Activated / ContextAction | ノードIDをアプリに通知、複数選択を保持 |
| PP-HYB-014 | ActionResult::NotHandled | FW対応の既定操作にフォールバック |
| PP-HYB-015 | 存在しないRegistry IDの子ノード | 別ファイルに付け替えず診断可能 |
| PP-HYB-016 | 論理リソース削除 | ファイル本体を暗黙削除しない |
| PP-HYB-017 | 既存ProjectPanelModel利用 | 既存のTreeModel変換結果を維持 |

## Watcher停止境界の補完テスト

既存のPP-DIR-005（`tests/project_directory_watcher.rs`）とPP-HYB-012の停止・切替契約を補完する。非公開な通知受付状態をcrate内の単体テストから直接検証し、OSの通知到着時刻に依存しない。追加テスト3件を `src/project_directory_watcher/tests.rs` に配置し、非公開通知受付の実装と同時に親moduleの `#[cfg(test)] mod tests;` で有効化した。CI run 51094363064で3 OSとも追加3件と既存OSテスト6件の合格を確認した。coverage run 51094362865も成功（Watcher line 91.25%、関数100%、region 85.90%）。行100%・branch・実機結合は未確認。

| ID | 操作 | 期待結果 |
|---|---|---|
| PP-DIR-005-STOP-01 | 稼働中に通知を発行し、消費後にWatcher固有の通知受付を破棄。残ったコールバック経路から再度通知する。 | 稼働中のみpendingになる。破棄完了後はpendingにならない。 |
| PP-DIR-005-STOP-02 | 別threadでコールバックを同期点まで到達させ、停止完了を通知してからコールバックを実行する。反対順序も個別に評価する。 | 停止後の通知は拒否。停止前に確定した通知は保持。sleepやOSイベントの到着順に依存しない。 |
| PP-DIR-005-STOP-03 | 旧・新Watcherが同じRefreshHandleを共有する状態で新Watcherの通知を発行し、旧Watcherを破棄。消費後に旧・新から個別に通知する。 | 新Watcherの既存要求を消去せず、旧Watcherの遅延通知のみ抑止する。新Watcherは引き続き通知可能。 |

既存OS結合テスト6件（特に`pp_dir_005_dropped_watcher_stops_notifications`）は削除・緩和しない。Windows／Linux／macOSの通常CIとカバレッジ測定を行い、実際のhost連携はSAVE-RECOVERY-IT-SPEC-001で別途検証する。

## 検証レベル

- モデル単体: PP-HYB-001〜005, 007, 009〜011, 015, 017
- UI操作: PP-HYB-013, 014
- Registry / Resource Operation連携: PP-HYB-006, 015, 016
- Project lifecycle統合: PP-HYB-008, 012

## 受け入れ条件

Windows/Linux/macOSで`cargo test --all-targets --all-features`を成功させる。GUI操作は自動テストと別に実機検証の状態を記録する。未実装の項目を合格扱いしない。

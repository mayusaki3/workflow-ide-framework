<!--
HLDocS:LLM-MANAGED
doc_id: doc-20270101-kairi-project-open-decision-ui-design
lang: ja-JP
canonical_title: Application / Project Open判断画面 表示設計
document_type: spec
canonical_document: true
-->

[目次](../目次.md) > [仕様目次](仕様目次.md) > [第2章 Application / Project](02_Application_Project.md) > Open判断画面 表示設計

# Application / Project Open判断画面 表示設計

## 1. 目的・適用範囲

本書は[Application / Project仕様](02_Application_Project.md#212-open-project) §2.12のOPEN-UI-REQ-01〜07に対する表示設計を定義する。SR-UI-03-07-G3で確認された候補Project情報と実際の判断理由の表示不足を解消する。承認済みA案（既存判定機構を利用する表示改善）とB案（Save ID等の詳細を展開して確認）に従う。

基準はPR #8のcommit `929ab1e28656847d7f2dcfa8cf198aba3e4d0f22`。既存の `ProjectCommandResult::NeedsOpenDecision` による判断画面を対象とし、検査自体が失敗して既存エラー画面へ遷移する経路には適用しない。Open可能条件を拡張せず、公開API、新しいProject状態管理、復旧処理を追加しない。本書は設計段階の記録であり製品実装・テストの完成を示さない。

## 2. 画面構成

1. 既存のOpen判断画面のタイトルを維持する。
2. 「開く対象」として候補Project名とRootのフルパスを表示する。Current Projectのタイトルやフォルダ名から候補名を推測しない。
3. 実際の判断理由をFramework設定 → Application互換性 → Application整合性 → Resource操作の順で個別に表示する。正常状態は表示しない。
4. Open不可の場合は続行できないことを通常表示で明示する。理由が複数ある場合も省略しない。
5. 技術的詳細は理由ごとに展開できるようにする（§5）。
6. 既存の続行およびキャンセル操作を使用する。続行ボタンの文言は「続行して開く」とする。

長いProject名、Root、詳細理由は省略によって必要情報を失わないよう折り返し等で全体を確認可能とする。理由の増加・詳細展開によってキャンセルや続行ボタンへアクセスできなくならない構成とする。表示は既存のThemeおよびLocalizationに従う。

### 2.1 表示例（Framework設定欠落）

```text
プロジェクトの確認が必要です

開く対象
Project-B
D:\WORKPLACE\M1SH\DEV\Backups\workflow-ide-framework\SR-UI-03-EXIT\Project-B-G3

Framework設定ファイルが見つかりません。
続行する場合はFramework設定に復旧用の既定値を使用します。

[続行して開く] [キャンセル]
```

### 2.2 表示例（Save ID不一致・B案）

```text
Framework設定のSave IDが一致しません。
ProjectとFramework設定の保存識別情報が異なります。
続行する場合はFramework設定に復旧用の既定値を使用します。
▶ 詳細情報
```

「詳細情報」を展開した場合：

```text
▼ 詳細情報
Project Save ID:   <project_save_id>
Framework Save ID: <framework_save_id>
```

上記のProject名、Rootは画面例、Save IDは実際の値で置換する表示項目である。

## 3. 表示情報の取得元

`src/lib.rs` の `ProjectUiState.pending_open: Option<(ProjectContext, ProjectOpenResult, bool)>` を既存の表示元とする。表示のために候補状態を複製・永続化しない。

| 項目 | 取得元 |
|---|---|
| Project名 | `result.project_file.project.name` |
| Project Root | `context.root()`（Open対象Root。保存世代内のdata_contextではない） |
| Framework設定状態 | `result.framework_settings` |
| Application互換性 | `result.application_compatibility` |
| Application整合性 | `result.application_consistency` |
| Resource操作状態 | `result.pending_resource_operation` |
| 続行可否 | `project_open::open_can_continue(result)` |

フルパスは候補Rootの絶対パスを表示する。相対パスが渡された場合は、表示目的に限り既存の基準ディレクトリを使用して絶対パスとして扱う。実体の再検査やcanonicalizeで候補Rootを置き換えない。絶対パスが取得できない例外では取得不能を明示し、元のRoot表記を併記する。表示失敗を新しいOpen可否判定に使用しない。

## 4. 判断理由と通常表示

Framework設定異常3種類、Application data状態3種類、Resource操作異常2種類の合計8種類を区別する（Resource操作未完了と操作記録異常を分離）。表の各行は独立した表示条件とし、該当するすべての行を表示する。

| ID | 既存判定値 | 通常表示（ja-JP） | 通常表示（en-US） |
|---|---|---|---|
| OPEN-UI-R01 | `FrameworkSettingsOpen::MissingUseDefaults` | Framework設定ファイルが見つかりません。 | Framework settings file is missing. |
| OPEN-UI-R02 | `FrameworkSettingsOpen::InvalidUseDefaults` | Framework設定ファイルの内容に異常があります。 | Framework settings file is invalid. |
| OPEN-UI-R03 | `FrameworkSettingsOpen::SaveIdMismatch` | Framework設定のSave IDが一致しません。ProjectとFramework設定の保存識別情報が異なります。 | Framework settings Save ID does not match the Project Save ID. |
| OPEN-UI-R04 | `ProjectDataCompatibility::Converted` | Application dataの変換が報告されました。 | Application data conversion was reported. |
| OPEN-UI-R05 | `ProjectDataCompatibility::Incompatible` | Application dataに互換性がありません。 | Application data is incompatible. |
| OPEN-UI-R06 | `ProjectDataConsistency::Inconsistent` | Application dataに不整合があります。 | Application data is inconsistent. |
| OPEN-UI-R07 | `PendingResourceOperationOpen::Pending` | 未完了のResource操作があります。 | A resource operation is pending. |
| OPEN-UI-R08 | `PendingResourceOperationOpen::Invalid` | Resource操作記録に異常があります。 | The resource operation journal is invalid. |

- R01〜R03では既存の候補Framework設定構築が `FrameworkSettings::default()` を使用するため、「続行する場合はFramework設定に復旧用の既定値を使用します。 / If you continue, recovery defaults will be used for Framework settings.」を併記する。Application dataやResourceの復旧完了を意味しない。
- R04〜R06は `reason: Some(...)` の非空の詳細理由を共通説明に追加する。詳細理由がない場合も共通説明を表示する。Applicationの提供文言をFramework側で推測・自動翻訳しない。Convertedは検査結果を示し、候補の確定や保存を意味しない。
- `handled` と `can_recover` の値を独自のOpen判定や復旧操作へ使用しない。R06の `can_open` は既存判定に従う。
- 正常値 `Loaded`、`Compatible`、`Consistent`、`None` は判断理由として表示しない。

## 5. 詳細表示（B案）

詳細情報は理由ごとに初期状態で折りたたみ、利用者の操作で展開・折りたたみを切り替える。詳細のない理由には展開項目を表示しない。新しいOpen判断の開始時は折りたたみ状態とする。表示状態はUI内の一時的な状態だけであり永続化しない。操作可否、候補内容、Dirty、Event発行に影響させない。

| 理由 | 詳細表示の項目 | 取得元 |
|---|---|---|
| R02 Framework設定内容異常 | 詳細理由 | `InvalidUseDefaults.reason` |
| R03 Save ID不一致 | Project Save ID、Framework Save ID（両方） | `SaveIdMismatch.project_save_id`、`framework_save_id` |
| R07 Resource操作未完了 | 操作ID、操作種別 | `Pending(ResourceOperationJournal).operation_id`、`kind` |
| R08 Resource操作記録異常 | 詳細理由 | `Invalid.reason` |

R04〜R06のApplication提供理由は利用者の判断に必要なため通常表示に含める。詳細表示内だけにOpen不可の理由や既定値使用の説明を置かない。技術的詳細は既存文字列をそのまま示し、IDを変更しない。ResourceのApplication journal payloadは表示対象としない。

## 6. 操作と既存処理の維持

| 条件 | 表示・操作 |
|---|---|
| `open_can_continue(result) == true` | 続行・キャンセルを有効にする。続行後も既存Controllerによる確定処理・失敗条件が適用され、成功を事前保証しない。 |
| `open_can_continue(result) == false` | Open不可（「このProjectを開くことはできません。」）を明示し、続行を無効にする。キャンセルは有効。 |
| 続行 | 現行 `accept_open(context, result, adapter, confirmed_dirty)` 経路を維持する。 |
| キャンセル | 現行 `pending_open` 解除と `discard_pending_open()` を維持する。 |
| Application終了要求 | 判断待ちを上書きせず、既存 `request_exit()` の抑止・再要求契約を維持する。 |

既存 `open_can_continue()` におけるIncompatibleと `Inconsistent { can_open: false, .. }` の拒否条件を変更しない。両方が成立した場合にも双方の理由を表示する。Open確定、通常Open、Dirty確認、Project Event、Application Event、Watcher、Resource Registry、保存・復旧処理は変更対象外とする。

## 7. 多言語化設計

既存の `localization::text()`、`resources/locales/ja-JP.toml`、`resources/locales/en-US.toml` を使用する。§4の理由文言を日英で用意する。既存タイトル `project.attention.title` とキャンセル `common.cancel` を再使用する。旧「復旧用の既定値で開く」は判断理由共通の「続行して開く」に置き換える。既存公開APIは変更しない。

| 表示項目 | ja-JP | en-US |
|---|---|---|
| タイトル（既存） | プロジェクトの確認が必要です | Project requires attention |
| 対象 | 開く対象 | Project to open |
| 詳細見出し | 詳細情報 | Details |
| 詳細理由 | 詳細理由 | Details |
| Project保存識別情報 | Project Save ID | Project Save ID |
| Framework保存識別情報 | Framework Save ID | Framework Save ID |
| 操作ID | 操作ID | Operation ID |
| 操作種別 | 操作種別 | Operation type |
| Open不可 | このProjectを開くことはできません。 | This project cannot be opened. |
| 続行 | 続行して開く | Continue opening |
| キャンセル（既存） | キャンセル | Cancel |

操作種別は既存 `StoredOperationKind` の全種類（Import/インポート、Export/エクスポート、Rename/名前変更、Move/移動、Delete/削除、Replace/置換）を対応する言語で表示する。具体的なID、パス、Application提供理由、技術的詳細は実データを表示する。新規Localization keyの命名および実際のwidget構成は次の実装前テスト設計と整合させて決定する。

## 8. 変更対象・Traceability

| 要件 | 設計節 |
|---|---|
| OPEN-UI-REQ-01 | §2、§3 |
| OPEN-UI-REQ-02 | §2、§3 |
| OPEN-UI-REQ-03 | §4、§5 |
| OPEN-UI-REQ-04 | §2、§4、§6 |
| OPEN-UI-REQ-05 | §4、§6 |
| OPEN-UI-REQ-06 | §4、§7 |
| OPEN-UI-REQ-07 | §3、§5、§6 |

将来の製品変更対象は `src/lib.rs` のOpen判断画面の表示処理と既存の日本語・英語Localization resourceに限定する。表示用の内部処理を分離する場合にも公開APIを追加しない。今回の設計反映では製品コード・Localization resource・テストコードを変更しない。設計確認後、番号付きテストケースを作成して承認を得る。単体テストのカバレッジ100%要件、未解決のRoot異常通知、SAVE-RECOVERYの残存検証は維持する。

### 8.1 実装対応（2027-01-01）

承認済み表示設計および先行RED確認後、PR #8 HEAD `9b7a2e4c7d83f5207514d0e61f2fc2eee102d6a0` を基準に実装する。設計上の判定条件・Open確定契約・公開APIは変更しない。

- `src/lib.rs` の既存 `pending_open` から候補context/resultを参照し、private描画関数 `open_decision_target` / `open_decision_reasons` で表示する。理由ごとの独立した開閉状態は `ProjectUiState.open_decision_details` のみに持ち、新規判断時に折りたたみ・スクロール位置を初期化し、続行・取消時は破棄する。永続化しない。
- `open_decision_absolute_root` は絶対Rootを変更せず、相対Rootは表示用に現在ディレクトリと結合する。絶対パスにならない場合も含め、取得できない場合は「Project Rootの絶対パスを取得できません。 / The absolute Project Root could not be determined.」と元のRootを表示する。基準ディレクトリ取得はprivateの関数引数で分離し、再検査・canonicalize・続行可否の変更を行わない。
- ウィンドウ幅を画面に合わせて制限し、候補情報・理由・詳細は折り返し可能なスクロール領域へ配置する。Open不可説明および続行／取消はその外側に配置する。詳細は理由単位のボタンと開閉方向表示で切替える。
- 日英リソースに `project.attention.*` の共通25 keyを追加し、旧汎用メッセージ・旧ボタンkeyは互換性のため残すが判断画面からは使用しない。既存タイトル・キャンセルを再利用する。
- 先行テストの期待値を維持する。実機サイズ・Theme・文字折り返しと操作到達性、カバレッジおよび未到達条件は実装後検証で確認する。

### 8.2 操作領域の先行確保によるレイアウト修正（A案承認済み、2027-01-02）

基準 `9c578784e839e60e79987ead426a3289567d2293` の [Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53164302125)・[Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53164302005) でCOV-006の大画面初期操作不可視を全3 OS・日英で再現した。強制的にframeを進めて初めて続行可で第17frame、不可で第11frameに可視化、第3frame以降のheadless root repaint_delayはDuration::MAX（次の描画要求なし）。実機での経過秒数・自動再描画頻度は未検証だが、既存§2・§6の操作到達性に反する表示上の不具合と判定する。

#### 8.2.1 A案：既存Window内の操作領域を先に確保する（採用）

- Windowの初期高さや前frameの内容サイズからの段階的拡張に依存せず、各frameのWindow内の実使用可能領域（root viewport全体とは異なる）を使う。必要に応じて初期／上限サイズを設定して表示可能領域を確保する。
- Open不可の説明、続行／キャンセルを含む固定操作領域の必要高さを優先して確保し、本文のスクロール上限を残余高さ以下にする。必要高さは実フォント、利用可能幅、折り返し、ボタン行、項目間隔・余白に基づく。固定の画面高さ差し引き値だけで安全性を判断しない。本文の短いケースでは不必要なスクロール・空白を避ける。
- egui初回sizing passの非表示は許容するが、本文が表示されるframeで操作領域も到達可能とする。既存COV-006の第4frame判定を維持し、無入力で何度も強制再描画・Watcherの周期・pointer移動に頼って欠落を回避しない。
- viewport変更時も同じ計算を適用し、本文の全行到達性、理由展開、同一判断情報と詳細の保持、新判断時の位置初期化を維持する。640×480、1400×1000 logical pointsを既存検証入力とし、アプリ固有の最小サイズを新規規定しない。物理的に操作領域自体も収まらない極小サイズに対する仕様は別途決定する。
- 操作widget配置のために描画順序を変更する必要がある場合は局所的な選択結果を取得してから既存の続行／取消処理に渡す。候補確定・Event・Dirty・終了抑止・公開API・永続状態を変更しない。既存Localizationの原文も変更しない。

#### 8.2.2 B案：現在の自動拡張のまま再描画を追加

再描画で将来的に操作領域を可視化できる可能性があるが、複数frameの間の欠落やviewport変更時の再発を解消しない。利用者承認によりA案を採用し、B案単独は採用しない。

利用者のA案承認により、テスト仕様§7.7のCOV-006強化・COV-007追加を先行確定・配置する。実行結果確認後の製品修正は別工程とする。本案を実装済みとは扱わない。

#### 8.2.3 実装対応（2027-01-02）

承認に基づき、先行RED確認済みのPR #8 HEAD `03d451c228c24773cc174a81c8a650077f0fc6bc` を基準に `src/lib.rs` の表示処理だけを修正する。

- `open_decision_actions` にSeparator・Open不可説明・続行／取消の共通描画を集約する。戻り値は局所的なクリック結果で、状態管理を行わない。
- `open_decision_body_height` は同じ操作描画を実Window内容幅の独立ID・非表示・非操作のsizing子Uiで実行し、実際の最小レイアウト高さと本文後の項目間隔を計測する。親カーソル・判定状態を進めず、クリック結果は使用しない。
- Window内容領域の下端、現在のclip下端、viewport下端から同じWindow Frameの下余白を除いた位置の最小値から、現在の内容開始位置と操作必要高を引いて本文上限を算定する。ScrollAreaは残余高さに制限し、短文時の `auto_shrink([false, true])` を維持する。極小領域での計算上の正のScrollArea高さ1 logical pointはアプリ最小サイズの新設ではない。
- 本文の後に実操作を一度描画し、得た局所クリック結果を従来の続行／取消経路に渡す。候補、詳細、スクロール初期化、Controller/Adapter、Event、Dirty、終了抑止、Localization・公開API・保存処理を変更しない。再描画要求の追加は行わない。
- 現行Windowの既定高さと幅制限を維持する。利用可能高さの計算は各frameで行うが、viewport全体への強制拡大は行わない。全件Greenと100% coverageを実装だけで保証せず、CIおよびWindows実機の別工程で確認する。

egui 0.34.3の [Window](https://github.com/emilk/egui/blob/0.34.3/crates/egui/src/containers/window.rs)、[Resize](https://github.com/emilk/egui/blob/0.34.3/crates/egui/src/containers/resize.rs)、[Ui::new_child](https://github.com/emilk/egui/blob/0.34.3/crates/egui/src/ui.rs)、[ScrollArea](https://github.com/emilk/egui/blob/0.34.3/crates/egui/src/containers/scroll_area.rs)、[Frame](https://github.com/emilk/egui/blob/0.34.3/crates/egui/src/containers/frame.rs) を参照。

## 9. 参照元

- [Application / Project仕様](02_Application_Project.md)
- [SAVE-RECOVERY仕様](02_Application_Project_SAVE-RECOVERY_仕様.md)
- [PR #8](https://github.com/mayusaki3/workflow-ide-framework/pull/8)
- [基準ソース：lib.rs (Open判断画面)](https://github.com/mayusaki3/workflow-ide-framework/blob/929ab1e28656847d7f2dcfa8cf198aba3e4d0f22/src/lib.rs#L3064)
- [project.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/929ab1e28656847d7f2dcfa8cf198aba3e4d0f22/src/project.rs)
- [project_open.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/929ab1e28656847d7f2dcfa8cf198aba3e4d0f22/src/project_open.rs)
- [project_controller.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/929ab1e28656847d7f2dcfa8cf198aba3e4d0f22/src/project_controller.rs)
- [project_resource.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/929ab1e28656847d7f2dcfa8cf198aba3e4d0f22/src/project_resource.rs)
- [resource_journal.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/929ab1e28656847d7f2dcfa8cf198aba3e4d0f22/src/resource_journal.rs)
- [ja-JP](https://github.com/mayusaki3/workflow-ide-framework/blob/929ab1e28656847d7f2dcfa8cf198aba3e4d0f22/resources/locales/ja-JP.toml) / [en-US](https://github.com/mayusaki3/workflow-ide-framework/blob/929ab1e28656847d7f2dcfa8cf198aba3e4d0f22/resources/locales/en-US.toml)

---

[目次](../目次.md) > [仕様目次](仕様目次.md) > [第2章 Application / Project](02_Application_Project.md) > Open判断画面 表示設計

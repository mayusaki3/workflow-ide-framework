目次 > LLM_WORKSPACE > worklog > SAVE-RECOVERY Resource復旧設計 WorkLog

# SAVE-RECOVERY Resource復旧設計 WorkLog

## 現在状態

- SAVE-RECOVERYの仕様策定段階。実装・テストは未着手。
- 仕様配置はA案で確定。第5章Resourceの中心仕様を先行し、第2章Application / Project、第4章Panel、テスト仕様へ展開する。
- 既存REG-001等は維持し、正式仕様移行時に重複を整理する。
- HLDocSはmainのv0.6.1系を参照。共通仕様14要素とspec用テンプレート・生成プロンプトの取得を確認した。
- SAVE-RECOVERYのWorklogが未作成であったため、本書を新規作成する。

## 決定事項

### 復旧とSave As

- プロジェクトルート消失後もメモリ上のプロジェクト、Registry、アプリ編集状態を保持する。
- Save Asで救出可能な内容を保存する。アクセスできないファイルのみの内容は復元不能として報告する。
- 不完全なSave Asには利用者の明示的な同意が必要。取消・失敗時はメモリ状態を維持し、部分保存を正常完了と扱わない。
- MissingリソースはResource IDと相対パスを保持し、旧ルート絶対パスに依存しない。新ルートに同じ相対パスで再出現した場合、検証成功後に復旧する。

### Resource検証

- Framework共通検証は存在・アクセス・種別。アプリ固有検証は任意に提供でき、必須・任意の区別を持つ。
- 必須検証の失敗またはスキップは復旧を阻止する。任意検証の警告は復旧を阻止しない。
- 非同期ワーカープール上限2。Resource ID単位で重複要求を統合し、旧generationの結果を破棄する。ポーリングしない。
- 同一ファイルが検証中に変更された場合、通常は実行中検証を強制中止せず、旧結果を破棄して最新状態で再検証する。
- 優先度は利用者操作が高、OS通知が通常。同優先度内FIFO。高優先度3件開始後、通常優先度1件の公平性を設ける。
- 通常優先度の保留要求に利用者操作が来た場合、高優先度キュー末尾へ昇格し、降格しない。
- 固定キュー上限は設けず、Resource IDあたり保留要求は最大1件。pending/running/high/normal/maxWait/coalesced/promotedを計測する。
- プロジェクト切替で旧セッション保留要求を無効化し、実行中は協調キャンセルする。切替時に完了待ちしない。再オープンは新セッション。ワーカー上限2は共有。
- 協調キャンセルはセッション切替、Resource削除、対象無効化時。アプリ検証器のキャンセル対応は任意。
- Registry反映はセッション有効・Resource登録・対象有効・generation最新・キャンセルなし・対象同一を確認した同期境界で行い、その後Panelへ通知する。

### 状態・診断・UI

- Resource StatusとValidation Statusは分離する。Missingは検証成功まで維持する。Validation Statusはメモリのみ保持する。
- 再オープン時、Missingは通常優先度で自動検証。それ以外はアクセスまたは変更時に検証する。永続化された状態を検証なしに信頼しない。
- 未検証Resourceを必要とする操作は高優先度検証の成功を待ち、失敗時はエラー。無関係な操作は継続できる。
- 診断情報はresourceId/sessionId/validationGeneration/errorCategory/errorCode/message/source/occurredAtを持つ。安定したコードとローカライズ可能なメッセージを用いる。
- 現在の診断とログを分離する。再検証中は旧診断を内部保持し、成功で消去、失敗で置換、切替・削除で消去する。
- 独立した複数エラーを収集する。実施できない検証は原因ID付きSkippedとして扱う。
- アイコン優先順位はValidating > Error > Warning > Pending > Normal。子孫の状態を親へ伝播する。Cancelは表示しない。
- Pendingは静的、Validatingは共通位相のアニメーション。非表示中は表示処理を停止し、再表示時に最新状態を反映する。
- UI更新はコンポーネント単位Dirty Flagを用い、更新成功時に同時変更を失わないようクリアする。中央集約ルーティングは新設しない。

## 作業記録（2026-11-24）

- 第5章Resource中心仕様を作成済み（93436c58）。
- 仕様目次の第5章へリンクを追加済み（c57c76e）。
- GitHub直接更新時はtrue_outを使用するという利用者指示を確認済み。
- 新規仕様のLLM-MANAGED、先頭・末尾ナビゲーション、相対リンクの存在、目次からの参照を個別確認済み。HLDocS全規約の機械検証は未実施。
- 第2章Application / ProjectのSave As復旧仕様を作成済み（aef9c5c1）。仕様目次へ未実装と明記して追加済み（3685ada7）。
- 次工程は第4章Panelの検証状態表示・UI更新仕様。実装・テストは未着手。

## 作業記録（2026-11-25）

- 第4章Panelの状態表示仕様を作成済み（9aa01faa）。仕様目次へ追加済み（6b929e24）。
- 第2章・第4章・第5章のSAVE-RECOVERY仕様書を配置済み。
- 次工程は番号付きテスト仕様の作成。テストコード・実装は未着手。
- HLDocS全規約の機械検証および既存実装との詳細整合確認は未完了。

## Resourceテスト仕様作成記録

- Resource単体テスト仕様15検証単位を作成（124e9c3a）。各単位内の列挙条件は個別検証する。
- Resource仕様へ対応sec_idを反映（b9f83f42）。本文は維持。
- 独立したテスト仕様目次は指定パスに存在しないため、現行のドキュメント目次のテスト仕様欄へ追加（7c73a729）。
- sec_idの重複なし、15参照の解決を確認（PASS）。全規約検証は未実施。
- 次工程はApplication / Project単体テスト仕様。テストコード・実装は未着手。カバレッジは未測定。

## Application / Projectテスト仕様作成記録

- Save As復旧単体テスト仕様6検証単位を作成（8041deda）。各単位の列挙条件は個別検証する。
- 対応仕様へsec_idを反映（656ba388）。本文は維持。
- ドキュメント目次へ追加（2a4fb004）。
- sec_id重複なし、6参照の解決を確認（PASS）。
- 次工程はPanel単体テスト仕様。テストコード・実装は未着手、カバレッジ未測定。

## Panelテスト仕様作成記録（2026-11-26）

- Panel単体テスト仕様7検証単位を作成（35b57109）。各単位の列挙条件は個別検証する。
- 対応仕様へsec_idを反映（8b06f79c）。本文は維持。
- ドキュメント目次へ追加（d74d83c3）。
- sec_id重複なし、7参照の解決を確認（PASS）。
- 単体テスト仕様3文書、計28検証単位を配置済み。次工程はSAVE-RECOVERY結合テスト仕様。
- 実描画品質と領域間実連携は結合検証で扱う。テストコード・実装は未着手、カバレッジ未測定。

## Panelテスト仕様確認記録（2026-11-26）

- Panel単体テスト仕様7検証単位、対応仕様へのsec_id反映、目次リンクがdevelopに存在することを確認。新規作成要求は既存ファイルのため422となり、既存成果物を維持した。
- sec_id重複なし、7参照の解決を確認（PASS）。単体テスト仕様は計28検証単位。
- 次工程はSAVE-RECOVERY結合テスト仕様。テストコード・実装は未着手、カバレッジ未測定。

## 結合テスト仕様作成記録（2026-11-26）

- 結合テスト仕様8検証単位を作成（aca2f3e2）、目次追加（bcc0b18b）。
- 既存3仕様のsec_idへの参照25件を照合（PASS）。既存仕様本文は変更なし。
- 単体28・結合8検証単位。テスト仕様4文書の配置完了。
- 次工程はHLDocS規約、既存仕様との整合性、網羅性の検証。結合テスト固有sec_idの形式・全体一意性と複数参照の規約適合性も確認する。
- テストコード・実装は未着手。カバレッジ未測定。

## 最終整合性検証・中間結果（2026-11-26）

- SAVE-RECOVERYの仕様3・テスト仕様4文書を再取得。doc_id形式7/7適合、文書内sec_id重複なし、仕様参照53/53解決、先頭末尾階層表記7/7一致。
- 結合テストの8 sec_idが連番由来でTraceability 4.2に不適合。規約10の検査時自動修正禁止に従い変更していない。恒久成果物公開前のTraceability再構成として修正するか確認する。
- doc_idは形式上適合。リポジトリ全体の一意性、全リンク、生成前提条件、既存仕様との整合性・網羅性は未検証。
- テストコード・実装には進まない。

## Traceability再構築記録（2026-11-27）

- 利用者承認A案に基づき、結合テストの連番由来sec_id 8件をランダムな24桁16進識別子へ再付与（ef2738dc）。
- 再取得一致、文書内一意性、識別子以外の本文不変、既存仕様参照25件維持を確認。
- 旧IDのGitHubコード検索は該当なし。ただし検索対象は既定ブランチであり、develop全体の参照不存在は未確認。ローカルcloneはDNS解決失敗。
- 次工程はdevelop全体の参照確認、残りのHLDocS・仕様整合性検証。コード作成は未着手。

## 保存成立契約の確定（2026-11-27）

- 利用者承認A案：完全保存・同意済み欠落保存ともSave As成功。復旧完全性は保存結果で区別し、既存SavedAsを通知する。専用イベントなし。MissingのみではDirtyを維持せず、未保存編集のDirtyは維持する。
- 既決定のPanel方針（通常状態表示はアイコンのみ、中央集約通知ルーティング新設なし）を明文化。
- 仕様2文書・テスト仕様3文書を更新し再取得照合。
- 02_仕様/02_Application_Project_SAVE-RECOVERY_仕様.md (9d4d28c1): PASS
- 02_仕様/04_Panel_SAVE-RECOVERY_状態表示仕様.md (a9ff65bf): PASS
- 04_テスト仕様/02_Application_Project_SAVE-RECOVERY_テスト仕様.md (6ea5363b): PASS
- 04_テスト仕様/04_Panel_SAVE-RECOVERY_テスト仕様.md (8163d6d3): PASS
- 04_テスト仕様/SAVE-RECOVERY_結合テスト仕様.md (68efe468): PASS
- doc_id、sec_id、テスト番号は維持。次工程は残りのHLDocS適合性と網羅性検証。コード未着手。

## Resourceテスト網羅性レビュー（2026-11-27）

- Resource単体15検証単位を照合。003/006/007/008/009/015の境界条件を補完（332c9376）。識別子・番号維持。
- 001について、Availableだった対象の変更・必須検証失敗時のResource Status遷移が仕様に明示されていないため利用者確認を要する。利用要求は有効な検証成功を前提とする既存契約を維持。
- Application / Project・Panel・結合テストの網羅性レビュー、HLDocS全規約検証は未完了。コード未着手。

## Resource Status再検証契約確定（2026-11-27）

- 利用者承認B案：直近確定Resource Statusを再検証中維持。実体消失確認時は即Missing。現在の必須検証失敗・未成立確定時はMissing。Availableのみでは新規利用を許可せず現対象の検証成功を待つ。
- Resource仕様、UT-SPEC-01-001/007、IT-SPEC-004を更新。結合テストに関連仕様参照3件を追加。既存識別子・番号維持。
- docs/ja-JP/02_仕様/05_Resource_SAVE-RECOVERY_復旧検証仕様.md (2176dae1): PASS
- docs/ja-JP/04_テスト仕様/05_Resource_SAVE-RECOVERY_テスト仕様.md (d1f307bc): PASS
- docs/ja-JP/04_テスト仕様/SAVE-RECOVERY_結合テスト仕様.md (561f102b): PASS
- 次工程はApplication / Project・Panel・結合テストの網羅性レビューおよび残存HLDocS検証。コード未着手。

## Application / Projectテスト網羅性レビュー（2026-11-28）

- 基本仕様とSAVE-RECOVERY仕様・単体テスト6単位を再取得照合。002/004/005/006の検証条件を補完（eabd4683）。001/003は既存条件維持。番号・識別子維持。
- 保存候補準備・永続化・確定記録、3 owner Dirty、確定前後の通知、旧ルート実体の誤参照を検証対象として明示。新規設計判断なし。
- 基本仕様の旧形式doc_idを確認。今回変更せず全体HLDocS監査対象とする。
- 次工程：Panel・結合テスト網羅性、全体HLDocS監査。コード未着手。

## Panelテスト網羅性レビュー（2026-11-28）

- Panel仕様と単体テスト7単位を再取得照合。003〜007の境界条件を補完（d0fe7263、再取得照合PASS）。001/002は維持。番号・識別子維持。
- 再検証の初期状態・任意警告、階層集約の削除境界、異なる開始時点の共通位相、非表示中の検証開始・完了、コンポーネント間Dirty独立性を明示。新規設計判断なし。
- 単体テスト仕様28単位のレビュー完了。次工程は結合テスト8単位の網羅性レビュー、残存HLDocS監査。コード未着手。

## 結合テスト網羅性レビュー（2026-11-29）

- 仕様3文書と結合テスト8単位を再取得照合し、001〜008の領域間連携・境界条件を補完（13abe029）。既存番号・doc_id・sec_id維持。仕様参照33件解決、再取得照合PASS。
- 単体28・結合8の仕様レベル網羅性レビュー完了。実行結果・コードカバレッジは未計測。
- 次工程は残存HLDocS適合性、既存仕様との整合性、develop全体の参照確認。コード未着手。

## 最終ドキュメント監査・機械検査（2026-11-30）

- HLDocS main共通14文書の本文取得・canonical_title対応確認。出力制限により全条文精査は未完了。
- SAVE-RECOVERY関連7文書の最新正本を取得し、doc_id形式・対象内一意性7/7、sec_id形式・文書内一意性64/64、仕様参照61/61、先頭末尾階層リンク一致7/7、メタデータ先頭配置7/7を機械確認。全項目PASS。
- develop全体の列挙手段は未確認。旧形式doc_id、旧sec_id参照残存、全体一意性、既存仕様整合、全条文適合は未完了。監査による仕様修正なし。コード未着手。

## 規約適用範囲と再Open状態契約の明確化（2026-12-01）

- HLDocS ENUM再掲規約§3、判定テーブル再掲規約§1.2・§2は生成プロンプト向けであり対象7文書への再掲義務なし。spec/testspec固有規約の全文精査は継続。
- 承認済みB案との整合のためResource仕様§8とUT-01-013のMissing維持の適用範囲を明確化。UT-01-001、IT-003、IT-004は既存条件で整合し変更なし。
- docs/ja-JP/02_仕様/05_Resource_SAVE-RECOVERY_復旧検証仕様.md：d959ff16e98f06325e186411632422f27c716af4、再取得照合PASS
- docs/ja-JP/04_テスト仕様/05_Resource_SAVE-RECOVERY_テスト仕様.md：eddd7cc6e7e47f63606fc9d62add1c27ba77fbf9、再取得照合PASS
- 番号・識別子維持、新規設計判断なし。次工程は階層リンク実在確認と既存仕様整合、残存HLDocS監査。コード未着手。

## 既存仕様との整合性整理（2026-12-03）

- 利用者承認A案に基づき、Application / Project仕様 §2.13・§2.14 の共通保存契約を明確化（b9e958e）。
- 合意された保存対象の全処理成功と保存確定、保存済み範囲のDirty解除、Root切替条件、個別SAVE-RECOVERY仕様への参照を反映。更新後の再取得一致を確認。
- 既存Application / Projectのdoc_id形式不適合およびREG-001のLLM-MANAGED欠落は別途整理対象。既存識別子は変更していない。
- 次工程はResource・Panel・Public I/Fとの整合性およびテスト仕様の網羅性確認。リポジトリ全体の参照・識別子検証は未完了。テストコード・実装には未着手。

## Resource既存仕様との整合性検証（2026-12-04）

- Resource SAVE-RECOVERY、REG-001、旧Project / Resource / Layout / Notification仕様、REG-002を取得して比較。所有権、ID・参照保持、Scope別パス、保存世代、セッション分離、Watcher異常分離は整合。
- 旧仕様§11の再出現時Restoredと必須検証成功条件の記述差、§16 ResourceState::RootUnavailableと独立したRoot状態の関係を整理対象とする。
- Locale変更時のValidation Target更新、検証状態と保存用Dirtyの関係、旧仕様§3の共通保存契約重複も確認対象。状態定義の整理方針は利用者確認待ち。
- 仕様本文・コードは変更していない。全体参照検証およびテスト網羅性検証は未完了。

## Root利用可能性の判定方針（2026-12-06）

- 利用者承認B案：Availableは存在・ディレクトリ種別・読み取り可能性で判定し、書き込み可能性は個別操作で判定する。読み取り専用RootはAvailableとし、状態判定目的の書き込み試験は行わない。
- Missingは不存在確認、Inaccessibleは存在確認不能またはディレクトリとして読み取り不能。原因は診断情報として区別する。
- 次の検討事項はRoot異常の検出・復旧時の状態遷移と監視再設定。仕様本文への反映は関連契約確定後。コード未変更。

## Root回復時のWatcher復旧方針（2026-12-08）

- 利用者承認A案：MissingとInaccessibleで共通の復旧契約を適用する。Root状態とWatcher状態を独立管理し、既存確認契機における確認結果でRoot状態を更新する。周期的ポーリングなし。
- Root回復時に正常なWatcherは維持し、異常なWatcherは明示的な再監視操作で再設定する。RootのAvailableへの遷移だけでWatcherをActiveとしない。
- 次の確認事項はResourceState::RootUnavailableの除外と、Root異常時の個別Resource状態・利用判定の境界。仕様本文・コード未変更。

## 復旧設計の簡略化方針（2026-12-08）

- 利用者承認A案：Root異常からの復旧は既存Open／Close契約を再利用するプロジェクト開き直しを基本とし、専用Reload・メモリ引継ぎ機構を設けない。
- Root異常検出・通知、メモリ状態保持、Save As救出、通常の個別Resource検証は維持する。Root回復専用処理、Watcher個別再設定、検証結果引継ぎ、回復時の状態同期は削減対象とする。以前の明示的再監視方針は今回の方針に基づき見直す。
- 開き直しは既存Dirty確認を利用し、新セッションでRegistry・Watcher・検証状態を再構築する。開き直し失敗時は元のメモリ状態を失わない。
- 次工程は最新の既存Open契約・SAVE-RECOVERY仕様・テスト仕様を照合し、維持・削除・変更対象を洗い出す。個別仕様の削除は未実施。コード未変更。

## 開き直し方式の削減対象確認（2026-12-08）

- 最新のApplication / Project基本仕様、Application / Project・Resource SAVE-RECOVERY仕様、Application単体・結合テスト仕様を照合。既存Open確定境界、Dirty確認、新Session IDを再利用可能。
- Application個別仕様§3、Resource個別仕様§11、UT-SPEC-02-001、IT-SPEC-001の明示的監視再設定規定を削減・置換候補とする。IT-SPEC-005の既存セッション切替検証は維持する。
- 開き直しは旧Projectを先に破棄せず、既存Openの確定境界を利用する案を確認対象とする。失敗・取消時の状態保持と既存Dirty確認を維持する。実装上の対応可否は未検証。
- Watcher専用仕様の所在、他文書の参照、全テストへの影響は未確認。仕様本文・テスト仕様・コード未変更。

## 既存Openによる復旧への仕様変更（2026-12-08）

- 利用者承認A案：現在Rootを既存Openへ渡し、既存Dirty確認を適用する。Open成立まで旧Projectを破棄せず、失敗・取消時は維持する。成功時は新規セッション。
- Application仕様§1・§3（565e837）、Resource仕様§11（9f1d4af）、UT-SPEC-02-001（6efa6f1）、IT-SPEC-001（f182c6e）を更新。Root消失・アクセス不能を対象とし、専用復旧・個別再監視・旧結果引継ぎを除外。4文書再取得一致およびsec_id/ref不変を確認。
- 次工程は既存Open実装の同一Root対応、旧仕様・Watcher関連規定の残存確認、不要な状態・処理の削減確認。全体Traceability・テスト網羅性は未検証。コード未変更。

## 既存Open実装の再利用調査（2026-12-09）

- developのproject_controller.rs、lib.rs、project_open.rs、project_adapter_erased.rs、project_directory_watcher.rs、resource_state.rs、旧Resource仕様を確認。accept_openはFramework状態の構築成功後にsession等を置換する。同一Root拒否は確認範囲にない。
- lib.rsのOpenedイベントは既にWatcher破棄・Panel初期化を行うため、専用再監視不要。open_project_atとcontroller.openにDirty確認がない。通常Openにも共通する修正候補。Application inspectorは可変参照を取るため、失敗・取消時のApplication状態保持は未確認。
- resource_state.rsのRootUnavailableはRoot状態から都度導出され、全Resourceの状態書換えを必要としない。以前の削減理由を訂正し、既存状態の維持を含め再評価する。
- 次の確認は通常Openと開き直しの共通Dirty確認契約。実行テスト、全参照確認、Application実装確認は未実施。仕様本文・コード未変更。

## Dirty確認共通化方針（2026-12-10）

- 利用者承認A案：通常Open、同一Projectの開き直し、Closeに共通Dirty確認を適用し、既存確認UIを再利用する。復旧専用確認処理は設けない。
- Dirty確認成立と旧Project破棄を分離し、Open失敗・取消時は旧Projectを維持する。
- 次工程は既存Dirty確認UI・Application inspector契約を確認し、共通Open/Close契約と対応テスト仕様への最小変更を整理する。RootUnavailableは既存導出状態として維持可能か確認する。仕様本文・コード未変更。

## 共通Dirty確認とAdapter契約の調査（2026-12-11）

- 最新のApplication基本仕様§2.9～2.15、src/lib.rs、src/project_adapter.rs、src/resource_state.rsを確認。既存Dirty確認UIは破棄してClose／取消の二択で、実行先がCloseに固定される。共通UI再利用候補。
- 既存Inspector APIにCurrent Projectの編集中状態を変更しない明示契約が不足。検査と確定の分離による状態保持を提案する。Application側の実際の読み込み・切替契約は未検証。
- RootUnavailableは都度導出値であり、永続状態ではない。既存方式維持を推奨するが利用者未承認。現行Availableはファイル存在・種別確認であり検証成功を保証しない。
- 次の判断はInspectorの非破壊契約。仕様本文・テスト仕様・コード未変更。

## Application検査の非破壊契約確定（2026-12-13）

- 利用者承認A案：通常Open・同一Root再Openの互換性／整合性検査ではCurrent Projectの編集中状態を変更しない。検査と切替確定を分離し、失敗・取消時は旧Projectを維持する。
- Application固有状態はApplication側が管理し、Framework専用の退避・復元機構を設けない。既存APIを優先するが、Application側の確定処理の実現可否は未検証。
- 次工程は承認済み共通Dirty確認・非破壊検査契約を基本仕様と対応テスト仕様へ最小限反映する。RootUnavailable維持案は未承認。仕様本文・テスト仕様・コード未変更。

## 共通Open／Dirty確認契約の仕様反映（2026-12-16）

- 2026-12-10および2026-12-13の利用者承認A案を反映。Application / Project基本仕様 §2.9、§2.10、§2.12、§2.15へ非破壊検査、共通Dirty確認、旧Project保持とOpen確定、同一Root通常Openによる開き直しを集約。SAVE-RECOVERY固有仕様は基本仕様を参照する。
- 通常Open・同一Root Open・Closeの共通契約、検査時の旧Application状態保持、承認と破棄の分離、失敗・取消時の状態保持を既存UT-SPEC-02-001、IT-SPEC-001およびProject Eventテストに反映。専用Reload／確認UI／退避復元の追加なし。
- docs/ja-JP/02_仕様/02_Application_Project.md（a8dad2a5）：再取得照合PASS
- docs/ja-JP/02_仕様/02_Application_Project_SAVE-RECOVERY_仕様.md（1ed7968e）：再取得照合PASS
- docs/ja-JP/04_テスト仕様/02_Application_Project_SAVE-RECOVERY_テスト仕様.md（a103d236）：再取得照合PASS
- docs/ja-JP/04_テスト仕様/SAVE-RECOVERY_結合テスト仕様.md（45ab717c）：再取得照合PASS
- docs/ja-JP/04_テスト仕様/02_Application_Public_IF_テスト仕様.md（fd4605a9）：再取得照合PASS
- 既存doc_id、sec_id、refおよびテスト番号を維持。基本仕様とPublic I/Fテスト仕様の旧doc_id形式は全体監査対象として維持。既存API Referenceは現行実装の記載であるため今回は変更していない。
- 次工程：Application側のOpen確定処理の実現可否と既存APIでの対応範囲を確認し、必要最小限の実装設計を整理する。RootUnavailable維持案は未承認のため変更対象外。テストコード・実装未変更、実行検証・カバレッジ測定・HLDocS全体監査は未実施。

## Application Open確定境界の実装調査（2026-12-16）

- developのsrc/project_adapter.rs、src/project_adapter_erased.rs、src/project_open.rs、src/project_controller.rs、src/lib.rs、src/project_event.rs、src/project_lifecycle.rs、Application / Project基本仕様、Public I/F設計を確認。
- Inspectorは互換性／整合性の判定結果のみ返す。Controller::accept_openはAdapterを受け取らず、session、settings、Registry、metadataを構築・置換するだけ。Application管理状態を確定する一般的な失敗可能APIが存在しない。
- Openedイベントは確定後の通知で戻り値なし。既存の通知契約を保つ限りApplication読み込み失敗の判定には使用できない。examples/sample_application.rsとsample_minimum_application.rsのAdapterは状態を持たず、実データ切替を検証できない。
- Generation OpenはProject Rootとgeneration内のApplication data位置を分離して検査し、accept_openでsnapshot照合および世代整合性を確認している。既存の保存世代検証を維持する。
- 提案A（推奨、未承認）：ApplicationProjectAdapterへ失敗可能なOpen確定メソッド1件（仮称open_project_data）を追加する。引数はProject Root、Application dataを読むProjectContext（通常保存はRootと同一、世代保存は検証済みgeneration）、保存済みdata version。既存Inspectorは非破壊のまま利用する。Framework候補状態の準備・検証完了後にAdapterを呼び、Adapterは候補読込み成功後のみApplication状態を置換、Err時は旧状態・保存済みデータを維持する。成功後にFramework候補を確定し既存Openedを通知する。通常Openと同一Root Openで同一契約。accept_openへのAdapter引渡しと共通Dirty確認を調整する。専用Reload、専用rollback、追加イベントなし。Application固有状態を持たないAdapterも明示的に成功を返す案。
- 代替B（未承認）：Application候補の準備・確定を別APIに分ける方式。候補寿命や取消処理が増えるため、現要件ではAを優先する。
- 既存UIのrestore_project_workspacesはController確定後に実行され、失敗時はメッセージを表示するがOpenedを抑止しない。Application Open確定との責務を混同せず、既存Workspace仕様との整合を後続で確認する。
- 次工程：A/Bの利用者判断後に設計を確定・記録し、既存テスト仕様の具体化、テストコード、実装の順に進める。RootUnavailableは未承認のまま。コード・正式仕様・テスト仕様は未変更。実行検証なし。

## Application Open確定APIの設計確定（2026-12-17）

- 利用者承認A案（Open確定用APIを1つ追加）。ApplicationProjectAdapterの必須methodをopen_project_data(project_root, data_context, stored_data_version) -> Result<(), Self::Error>とし、通常保存・保存世代方式の読み込み位置を明示する。既存の世代Open可能条件は変更しない。
- 非破壊検査・利用者承認・Framework候補構築および既存世代検証を先行し、Adapter成功後にFramework候補を確定する。失敗・取消時は旧状態を保持し、Openedを通知しない。追加の準備／確定／取消API、rollback、専用Reload、追加Eventは設けない。状態を持たないAdapterも明示的に成功を返す。
- 基本仕様§2.9、§2.12へmethod契約と確定順序を反映し、Public I/F設計§5へOpened通知境界を反映。UT-SPEC-02-001、IT-SPEC-001、PRJ-EVT-02/04/10の検証条件を補完。
- docs/ja-JP/02_仕様/02_Application_Project.md（42d15a0b）：再取得照合PASS
- docs/ja-JP/02_仕様/02_Application_Public_IF_設計.md（3c3c2015）：再取得照合PASS
- docs/ja-JP/04_テスト仕様/02_Application_Project_SAVE-RECOVERY_テスト仕様.md（ddfa63a5）：再取得照合PASS
- docs/ja-JP/04_テスト仕様/SAVE-RECOVERY_結合テスト仕様.md（f4782705）：再取得照合PASS
- docs/ja-JP/04_テスト仕様/02_Application_Public_IF_テスト仕様.md（e1f3e927）：再取得照合PASS
- 既存doc_id、sec_id、ref、テスト番号を維持。現行実装を記載するAPI Referenceはコード実装後に同期する。旧形式doc_idは全体監査対象として維持。
- 次工程：既存テストコードの配置・実行環境・対象網羅性を確認し、承認済み設計に沿う番号付きテストコードを先行作成する。Workspace UI復元失敗の扱いは既存仕様との整合確認対象。RootUnavailableは未承認のため変更なし。本工程では正式仕様・テスト仕様のみ変更、テストコード・製品コード未変更、実行検証・カバレッジ測定・HLDocS全体監査未実施。

## Open確定契約の先行テスト（2026-12-18）

- developの基本仕様、UT-SPEC-02-001、IT-SPEC-001、Public I/Fテスト仕様と既存tests一覧を取得。tests/project_open.rs、project_controller.rs、project_save_generation.rs、project_lifecycle_integration.rs、application_public_if.rsおよび関連製品コードを確認。既存の世代照合・保存整合性テストを維持する。
- `tests/pending/project_open_commit.rs` に番号付き先行テスト13件を登録（22987937、再取得照合PASS）。実データを読み込む状態保持Adapterで、3 owner Dirty、同一Root、通常／世代の確定引数・順序・失敗、判断後の失敗、世代変更、Root消失、初回Open失敗を検証する。
- UT-SPEC-02-001に枝番01〜13およびコード配置・残存検証を記録（69f5d39e、再取得照合PASS）。既存doc_id、sec_id、refと親テスト番号を維持。
- 新必須Adapter methodが未実装のため、既存developのCargo標準テスト対象へ未コンパイルのテストを混入させないようtests/pendingへ一時配置した。実装時にtests/project_open_commit.rsへ移す。先行テストでは既存closeと同様の明示承認引数をController::open(context, adapter, confirmed_dirty)およびaccept_open(context, result, adapter, confirmed_dirty)の仮の引数形として採用。正式Controllerシグネチャは実装前の整合確認対象。
- 実行環境にcargo/rustc/rustfmtがなく、リポジトリのgit直接取得はTLS証明書エラー。GitHubコネクタによる取得・登録・再取得照合のみ実施。コンパイル、テスト実行、カバレッジは未確認。製品コード・既存テストコードは変更していない。
- 次工程：UI取消・Rootアクセス不能通知・Watcher/Openedの実連携・Save As救出および残存分岐の先行テストを既存テストと照合して補完する。Workspace UI復元失敗の扱い、RootUnavailable、HLDocS全体監査は未解決。本工程はテストコード作成の一部であり、完成・合格とは扱わない。

## Open確定テスト補完・実機検証分離（2026-12-18）

- 既存のWatcher通知/drop/監視対象識別（tests/project_directory_watcher.rs）、Panel lifecycle（project_panel_hybrid.rs）、Registry保存復元・失敗保持（registry_lifecycle_integration.rs）、Root状態（resource_state.rs）、保存世代・Save As（project_save_generation.rs、project_lifecycle_integration.rs）を照合。重複する部品テストは再利用する。
- tests/pending/project_open_commit.rsへUT-SPEC-02-001/14〜16を追加（12dfbb9e）：不整合候補のOpen可否、非ディレクトリRoot、完全にメモリから復旧できるSave Asの成功／失敗・再Open。合計16テスト関数。再取得照合PASS。非ディレクトリはOSアクセス拒否の代替ではない。
- Application単体テスト仕様に枝番14〜16と対象範囲を反映（bd2ade74）。結合テスト仕様IT-SPEC-001へ実機検証6単位、IT-SPEC-002へ2単位を追加（03ac9c1a）。再取得照合PASS、doc_id、sec_id、ref、親テスト番号維持。
- UI取消、Root異常通知、Opened／Closed／Closing通知、Watcher再構築、欠落Save Asの同意は実際のhostを使用する実機検証として記述した。模擬イベントを発火させるだけのテストやテスト専用Public APIは設けない。自動テスト化・実機実行は未完了。
- 先行Controllerテストの作成対象は16件までとし、カバレッジに基づく追加は製品実装後に判断する。現行環境にcargo/rustcなし。コンパイル、全テスト、カバレッジ、実機検証は未実施・未合格。製品コードは未変更。テスト対象の正式配置とControllerシグネチャは実装時に整合させる。
- 次工程：確定済みのOpen確定APIと共通Dirty確認に限定して実装前の最終整合確認を行う。欠落Save As救出全体、RootUnavailable維持案、Workspace UI復元失敗契約、HLDocS全体監査は別途残る。新規復旧機構を増やさない。

## Open確定・共通Dirty確認の実装前最終照合（2026-12-18）

- developのsrc、tests、examplesのRustファイル全件、Cargo.toml、CI定義、基本仕様、API Reference、日英localeを静的照合。先行テスト16件の実装対象を以下に限定する。
- project_adapter.rs／project_adapter_erased.rs：承認済み必須method open_project_data を追加し、型消去Adapterから転送する。既存のInspector、Save、Event契約を維持する。
- project_controller.rs：既存closeと同様のconfirmed_dirty引数をopen／accept_openに使用する。承認だけでDirtyを消去せず、非承認時は検査・確定を行わない。既存の一回限りのOpen候補照合を通常保存にも共用し、未検査のaccept_openや保存形式の切替による検証迂回を防ぐ。世代保存の既存snapshot／metadata／settings検証を維持し、確定時に検証したApplication data位置をAdapterに渡す。Framework側の失敗可能な候補構築を完了してからAdapterを呼び、成功後のみ現Projectを置換する。専用Reload／rollbackを追加しない。
- lib.rs：既存のconfirm_close／exit_after_closeフラグに代えて、Open対象またはClose／Exitを保持する単一の内部Pending Dirty操作を用いる設計。通常Open、同一Root Open、Recent Open、Close、Exitで確認UIを共用し、承認・取消後に操作を取り違えないようにする。Open判断待ち中のDirtyも無承認で破棄しない。日英localeの既存Close専用文言を共通化する。既存Opened通知とWatcher／Panel再構築経路を再利用する。
- 既存ApplicationProjectAdapter実装8か所（examples/sample_application.rs、examples/sample_minimum_application.rs、src/lib.rs内テスト、tests/project_adapter.rs、tests/project_controller.rs、tests/project_open.rs、tests/project_save_generation.rs、tests/registry_lifecycle_integration.rs）とController呼出元の変更を同時に行う。旧テストの失敗理由をDirty拒否にすり替えないこと。REG-LIFE-007は実際の検査経路でRegistry不正を検証できるよう調整する。先行テストは正式なtests直下へ移す。API Referenceを実装と同期する。外部利用側（Meridian等）のAdapter変更が必要になるが、本工程で他リポジトリは編集しない。
- CIのstep1-framework-sample.ymlはdevelop push／pull_request等で起動し、Ubuntuのfmt／clippyおよびWindows・Ubuntu・macOSのbuild／all-targets・all-features testを実行する。カバレッジ測定ジョブは確認できない。ローカルRust環境なしのため、未検証API変更をdevelopへ直接混入させず、一時作業ブランチでまとめて実装し、PR CIで検証してからdevelopへ反映する方法を推奨する（実装方法の提案、ブランチは未作成）。
- 本工程で変更するのはWorkLogのみ。実装、先行テスト正式配置、コンパイル、CI、カバレッジ100%確認および実機検証は未完了。RootUnavailable、Workspace UI復元失敗契約、欠落Save As救出全体、HLDocS全体監査は今回の実装範囲外として維持する。
- 次工程：承認済み契約の製品コード・既存テスト呼出元・API Referenceを実装単位として変更し、先行テストを有効化して検証する。

## Open確定API・共通Dirty確認の実装（2026-12-19）

- developのb9f8ab3を基点に一時ブランチ `feature/open-commit-dirty` で実装。必須Adapter method 1件、型消去転送、ControllerのOpen／accept_openの確定順序およびDirty確認、既存UIの共通確認に限定した。
- 既存候補照合を通常形式にも適用し、世代形式は同一検証済みgenerationを参照する。Rootが読めなくなった通常候補は確定できない。Application成功前に旧Framework状態は破棄しない。追加Public Reload／rollback／Eventなし。
- 既存Adapter 8か所と全Controller呼出元を対応。REG-LIFE-007を実ファイルの検査経路に変更。先行16件をtests直下へ移動し、テスト仕様・API Referenceの配置／引数を同期した。他リポジトリは未変更。
- ローカルRust環境なし。静的な呼出元照合のみ実施。CIでのコンパイル、全テスト、fmt、clippy、カバレッジ100%、実機検証は未確認。未検証のままdevelopへマージしない。次工程はPR上の検証結果確認と必要な修正。

## Open確定APIの初回CI検証・静的解析修正（2026-12-19）

- PR #8、commit 287b975、Actions run 50433146944。Windows・Ubuntu・macOSともライブラリとStep 1サンプルのビルド成功、cargo test --all-targets --all-features は各361件合格、失敗・ignoreなし。Open確定 UT-SPEC-02-001/01〜16 も各16件合格。
- fmtはsrc/lib.rs、src/project_controller.rs、src/project_open.rs、tests/project_open_commit.rsの4ファイル・47差分。CIのrustfmt差分を最新の該当ソースへそのまま適用した。
- Clippyは既存src/project_save_generation.rsのresource_metadata_is_unsafeに対するneedless_boolエラー（非Windows）の1件。cfg別の真偽式へ変更し、Windowsのreparse pointと全OSのsymlink判定を維持。規約の緩和・警告抑止・機能追加なし。Cargoのsoftbuffer未使用依存警告は別件であり変更しない。
- 修正後CIは未確認。カバレッジ100%測定・UI実機検証は未実施。developへは未マージ。

## Open確定APIの再検証・カバレッジ測定準備（2026-12-20）

- PR #8、commit e619a32、Actions run 50449340387の5ジョブが合格。fmt／clippy成功。Windows・Ubuntu・macOSのbuild／sample build／全テスト各361件合格、失敗・ignoreなし。UT-SPEC-02-001/01〜16は各16件合格。
- Application単体テスト仕様の100%条件は維持する。既存CIに測定がないため、一時作業ブランチにcoverage計測専用workflowを設ける。cargo-llvm-covのstable計測で全targets／全featuresのline・region・functionの集計と未実行行、JSONを取得する。初回は実測値把握のため閾値を設定せず、測定成功を100%合格とは扱わない。OS依存分岐・UI結合検証および不安定なbranch coverageの扱いは別途確認する。
- 測定専用workflowは今回の検証用であり、developへの恒久導入は別判断。製品コード・テスト仕様・テストコードの変更なし。カバレッジ結果を確認し、変更範囲と既存の未網羅範囲を区別して必要なテストを検討する。
- 参照: https://github.com/taiki-e/cargo-llvm-cov （オプション・CI導入例）
- developへのマージは未実施。UI実機検証、カバレッジ100%確認は未完了。

## Open確定APIのカバレッジ初回測定・不足テスト補完（2026-12-21）

- PR #8、commit 7835b0a、計測run 50609041762は成功。全体line 51.10%（11659行中5701未実行）、function 52.51%、region 48.03%。branchは未計測。coverage JSON artifact 17359431202。通常CI run 50609041660も5ジョブ合格。
- ファイル全体のline: project_adapter_erased.rs 97.48%、project_open.rs 91.78%、project_save_generation.rs 91.44%、project_controller.rs 85.69%、project_adapter.rs 75.38%、lib.rs 7.55%。既存GUIほかの未網羅は今回の改修と区別するが、100%合格条件を変更しない。
- PR差分の追加行番号とCI Uncovered Linesを照合。今回の変更行と重なる未実行行はController 12行、lib.rs 66行、その他の変更対象srcファイル0行。これは未実行行リストとの積集合であり、変更行coverage率・分岐網羅率を意味しない。既存行にも未実行箇所が残る。
- UT-SPEC-02-001/17〜20をテスト仕様に追記し、tests/project_open_commit.rsに対応する4件を追加：候補改変／確定権再利用拒否、通常metadata変更／消失、同一内容の別世代への切替、pointer消失／不正化。各ケースで旧Project・Dirty・Application状態保持、確定method未呼出を確認する。製品コード未変更。
- 同時I/O変化でしか到達しない経路およびUI取消／確定操作は未検証。実製品の分岐をテストのためだけに増やさない。追加テストのCI・再計測結果を確認後、残存範囲と実機結合検証を整理する。100%未達、develop未マージ。

## Open確定APIの追加テスト再検証・整形修正（2026-12-21）

- PR #8、commit 9659f07、通常CI run 50693013655。Windows・Ubuntu・macOSのbuild／全テスト各365件合格（失敗・ignoreなし）、UT-SPEC-02-001/01〜20は各20件合格。Clippy成功。fmtはtests/project_open_commit.rsの配列引数整形1箇所のみ不合格。CI提示差分を適用し、再検証待ちとする。製品コードおよびテスト内容は変更しない。
- coverage run 50693013648は成功。全体line 51.18%（11659行中5692未実行）、region 48.08%、function 52.51%。Controller line 86.99%（692行中90未実行）、region 86.39%、function 83.05%。その他の対象ファイルは前回と同値。branchは未計測。artifact 17392529003。
- 前回確認したControllerの変更行と重なる未実行行12行のうち7行が実行済みとなった。残りは164〜166行（再照合中のpointer消失）、225〜226行（UI取消経路）。lib.rsの変更行66行の未実行は残る。行番号は計測対象commit基準。積集合による比較であり変更行coverage率、分岐網羅率は未確認。
- 製品処理をテスト都合で増やさず、次工程で既存の番号付き実機結合検証と残存自動テストの検証方法を整理する。全体100%条件は未達のためdevelop未マージ。既存未網羅と今回の変更範囲を区別して評価する。

## Open確定APIの整形修正後CI・残存検証設計（2026-12-21）

- PR #8、commit 0080c01。通常CI run 50816173494は全5ジョブ合格（fmt、clippy、Windows／Ubuntu／macOSのbuild／全テスト各365件合格、失敗・ignoreなし、UT-SPEC-02-001/01〜20は各20件PASS）。
- coverage run 50816173582成功、artifact 17444905774。全体line 51.18%（11659行中5692未実行）、region 48.08%、function 52.51%。Controller line 86.99%（692行中90未実行）、region 86.39%、function 83.05%。前回と同一。branch未計測。製品コード未変更。
- Controller変更行の残存は164〜166（形式検出後のpointer消失）と225〜226（候補取消）、lib.rsの変更行66行はhost側経路。形式検出とresolveが独立した読み取りであり、途中のpointer消失は通常の決定的な自動テストで再現するための同期点がない。20の判断待ち中消失とは異なる。テスト専用製品APIや競合依存テストを追加せず、隔離Projectでのデバッガ停止による検証を候補とする。未計測の単体網羅を合格に読み替えない。
- 既存の世代互換性・整合性拒否（194〜196）と候補取消（225〜227）について既存仕様内の決定的な単体テスト21・22を設計。前者は既存世代用Adapterの検査結果切替、後者はcrate内から実際の候補取消と再確定拒否を検証する。テストコードは未作成。UIの実際の取消や通知・Watcher切替はIT-SPEC-001/001-01〜06を再利用する。追加機能・専用復旧機構なし。
- 次工程：21・22の番号付きテストコード作成、CIおよび計測。その後host結合検証と残存箇所の評価。既存コードを含む100%条件は未達、develop未マージ。HLDocS全体監査は未実施。

## Open確定APIの追加テスト21・22実装（2026-12-21）

- UT-SPEC-02-001/21をtests/project_open_commit.rsへ追加。実在する保存世代の検査結果を非互換・変換済み・不整合（can_open true／false）に個別設定し、確定処理未呼出、旧Project・3 owner Dirty・Registry・Application編集保持、旧／候補ファイルおよびpointer不変を確認する。
- UT-SPEC-02-001/22をsrc/lib.rsのcfg(test)内へ追加。既存RegistryテストAdapterを実データの保存・読込と確定回数を保持するfixtureへ変更し、同一Rootの実保存データを使ってOpen判断待ち・取消・取消済み候補の確定拒否・再検査後の確定成功を検証する。既存Registryテストも同fixtureを使用。UI操作の検証はIT-SPEC-001/001-02に残る。
- 製品コード、Public API、機能、合格条件は変更しない。テスト仕様の配置を同期。実行環境にcargo/rustfmtがないため、CIでのfmt／clippy／ビルド／全テストおよびcoverage再測定を待つ。未実行のため追加テスト合格とは扱わない。develop未マージ。

## Open確定APIのテスト21・22検証と整形修正（2026-12-22）

- PR #8、commit 6e850f5、通常CI run 50828804628：Windows・Ubuntu・macOSのbuild／全テスト各367件合格（失敗・ignoreなし）。UT-SPEC-02-001/01〜22は各22件合格。Clippy成功。fmtはsrc/lib.rsのテスト用path式1箇所のみ不合格。CI提示の整形差分を適用し再検証待ち。製品処理・テスト内容の変更なし。
- coverage run 50828804627成功、artifact 17450152261。Controller line 87.86%（692行中84未実行）、region 87.05%、function 84.75%。前回の未実行194〜196（世代検査拒否）、225〜227（取消）が実行済みとなり、今回変更行と重なる残存は164〜166の3行（初回形式検出後のpointer消失）。branch未計測。
- raw集計は全体line 51.61%（11758行中5690未実行）、region 48.67%、function 52.80%、lib.rs line 10.46%（3011行中2696未実行）。前回からcrate内テストコードが計測対象に加わり分母も増えたため、raw全体・lib.rsの増加を製品コードのカバレッジ改善と同一視しない。Controllerの分母は不変。UI実機結合は未実施であり、テスト22をUI検証の代替としない。
- 次工程：整形後のCI確認、IT-SPEC-001の実機検証環境・手順と競合再現の具体化。カバレッジ目的の製品機構追加は行わず、残存の既存コード網羅と今回の改修範囲を分けて評価する。100%条件は未達、develop未マージ。

## Open整形再検証・既存Watcher停止テストの失敗調査（2026-12-22）

- PR #8、commit 640dd31。通常CI run 50835531297全5ジョブ合格（fmt、clippy、Windows／Ubuntu／macOS各367テストPASS、UT-SPEC-02-001/01〜22各22件PASS）。
- coverage run 50835531316の初回attemptはtests/project_directory_watcher.rs:84のpp_dir_005_dropped_watcher_stops_notificationsで失敗（dropped watcher still notified）。計測は中断し、今回commitの網羅率は未取得。失敗の再現性確認のため同runの失敗ジョブ再実行を要求済み。再実行が合格しても初回失敗の記録を消さない。
- src/project_directory_watcher.rsとtests/project_directory_watcher.rsは現行developから同一内容。Watcherはnotify callbackから共有ProjectPanelRefreshHandleへ直接通知し、独自の停止境界を持たない。テストはdrop後に既存pendingを消費してから別ファイルを作成する。非同期callbackの遅延・競合が原因候補（未確定）。HostはOpened／Created／SavedAs／Closedで旧Watcherを破棄し、共有refresh handleを使用するため、Open再確定にも関係する。旧通知が新セッションの再描画要求となり得るが、旧データの混入はこのログからは確認されていない。
- 対応案（未承認）：Watcher内部の有効／無効と通知操作を単一の同期境界に置き、Dropで無効化を確定させる。破棄後の遅延callbackを無視し、共有refresh handle全体のクリア、待機時間追加、世代管理の追加、Public API追加をしない。既存の停止契約を決定的な単体テストで先に検証し、既存OS通知テストも維持する。原因確定・実装は未実施。
- 実機検証候補sample_applicationとsample_minimum_applicationを確認。統合サンプルは通常保存用Adapterを持つがApplication編集状態を確定時に読込まず、Application-owned Project Panel provider接続と世代検査対応もないため、IT-SPEC-001の全条件を単体で満たせない。既存サンプルで可能なFramework操作と状態保持Adapter／providerを用いた検証を分離する必要がある。今回は実機未実施、製品・テスト仕様・テストコード未変更。100%未達、develop未マージ。

## Watcher停止境界のA案確定・テスト設計（2026-12-22）

- 利用者承認A案。coverage run 50835531316の再実行（job 156902243828）も既存pp_dir_005_dropped_watcher_stops_notificationsで失敗。後続のWorkLogのみのcommit 34e9f7dのrun 50838155313は成功し、Controller line 87.86%、Watcher line 86.21%（58行中8未実行）、raw全体line 51.60%（11755行中5690未実行）。通常CI run 50838155342成功。間欠的な停止通知問題は再現済み、非同期callback遅延が原因候補であり厳密な発生順は未観測。
- 要件：破棄完了後に旧Watcherから共有RefreshHandleへ新規の更新要求を発行しない。停止前に確定した要求や他の通知元の要求をクリアしない。新Watcherは独立して動作する。ProjectのOpen／Close／Save As契約、Root状態、Registry、公開APIは変更しない。
- 設計：Watcher固有の非公開通知受付を所有するガードとコールバックが保持する共有状態（Arc<Mutex<Option<ProjectPanelRefreshHandle>>>を想定）を使用する。通知はlock中のSome判定と既存atomic通知発行を一体にし、ガードの破棄で同じlock下のOptionをNoneにする。通知受付ガードはOS Watcherより先に破棄し、開始途中の失敗経路でも無効になる構成とする。OS通知停止待ちのsleep／polling／retry・世代ID・Public APIは追加しない。短い排他区間で停止と通知を直列化する。既存の共有pendingを消費・消去しない。
- Project / Resource / Layout / Notification仕様 §12に停止境界を反映し、ProjectPanel Hybrid実装前テスト仕様へPP-DIR-005-STOP-01〜03（稼働／停止、同期順序、旧新Watcher分離）を追加。既存OSテスト6件は維持。次工程で番号付き決定的テストを先行作成し、それから製品処理を変更する。
- 本工程は設計・仕様・テスト設計のみ。テストコード・製品コード未変更、追加テスト未実行。100%条件は未達、develop未マージ。

## Watcher停止テストの先行作成（2026-12-22）

- 確定済み仕様§12およびPP-DIR-005-STOP-01〜03、現行Watcher／ProjectPanelRefreshHandle／既存OSテスト6件を照合。
- src/project_directory_watcher/tests.rsへ番号付きcrate内先行単体テスト3件を追加。1は稼働時の通知と破棄後の遅延callback拒否、2はmpsc同期で通知前後の停止順序を決定的に再現、3は同一RefreshHandleを共有する旧・新Watcherの独立性と既存pending保持を確認。OSイベントを偽装したテストではなく、製品の非公開通知発行経路を直接呼ぶ設計。sleep・時間依存なし。
- 非公開の仮のインターフェースはWatcherNotificationGate::new(refresh)とcallback()（別threadで保持・実行可能な通知関数）。callbackは所有者のdrop後も保持可能だが通知不可とする。実際のOS Watcherも同じcallbackを使用する。Public API追加なし。
- 親moduleの登録は製品処理実装時に行う。未実装の型を参照する先行テストを既存Cargoの自動検出対象へ混入させない。ProjectPanel Hybridテスト仕様に配置と未実行状態を記録。既存OSテスト・製品コード未変更、テストのコンパイル・実行・coverageは未確認。
- 次工程：確定済みのWatcher内部通知受付を実装し、先行テストを有効化、3 OS CIおよびcoverageを再計測する。100%条件未達、develop未マージ。

## Watcher停止境界の実装・先行テスト有効化（2026-12-23）

- 確定した§12の停止契約、PP-DIR-005-STOP-01〜03、および現行Watcher／RefreshHandleを再取得照合。src/project_directory_watcher.rsに非公開WatcherNotificationGateを実装。Arc<Mutex<Option<ProjectPanelRefreshHandle>>>を用い、callbackがlock内で有効性判定・更新要求発行を実行し、所有者Dropが同じlock内でNoneへ変更する。callbackは所有者から独立して保持可能。共有pendingを消去しない。
- OS Watcherの成功通知を同じcallbackへ接続。通知受付をOS Watcherより先に破棄するstruct field順とし、watch登録は構築済みインスタンスに対して行うため登録失敗時にも停止境界を通過する。OSエラーの既存診断ログは維持。OS待ちsleep／polling／retry、世代ID、Public APIは追加しない。既存Root判定・Open／Close／Save As処理・Registry・通知集約は未変更。
- 先行テスト3件を親moduleのcfg(test)で有効化。既存OSテスト6件、先行テストの内容は未変更。ProjectPanel Hybridテスト仕様の配置・状態を同期。
- 現行実行環境にcargo／rustc／rustfmtなし。静的照合のみ実施。PR CIのfmt／clippy／3 OSビルド・テスト、およびcoverage再測定待ち。Watcher停止契約・追加テスト合格・100%条件は未確認。develop未マージ。

## Watcher停止境界のCI検証・整形修正（2026-12-23）

- PR #8、commit 69361f3。通常CI run 51094363064でWindows／Ubuntu／macOSのbuild／全テスト各370件合格、失敗・ignoreなし。PP-DIR-005-STOP-01〜03およびtests/project_directory_watcher.rsの既存OSテスト6件が全OSでPASS。前回間欠失敗したdrop後通知停止テストも3 OSおよびcoverage実行でPASS。Clippy成功。fmtはWatcherNotificationGate::dropの1箇所のみ不合格で、CI提示差分を適用した。整形後CI未確認。
- coverage run 51094362865成功、artifact 17562211945。Watcher line 91.25%（80行中7未実行）、region 85.90%、function 100%。未実行行一覧は71、80、84、92、109、116（計測対象commitの行番号）。新設した通知受付／callback／Dropは未実行行なし。残存は既存のpath不正、root外等、OSエラー診断、監視なし、canonicalize失敗などの経路。ファイル行100%・region100%・branchは未達または未計測。
- Controller line 87.86%（692行中84未実行）、raw全体line 51.69%（11777行中5689未実行）、region 48.77%、function 52.96%。テストコードを含むraw集計。前回のWatcher間欠失敗は今回観測されないが有限回の合格で全タイミングの無故障を保証しない。整形修正後の再検証を行う。
- テスト仕様に結果を反映。今回の変更は整形のみ、製品動作およびテスト内容は不変。次工程はCI再確認とIT-SPEC-001の実機検証環境の準備。既存未網羅は今回改修と区別して整理する。100%未達、実機未実施、develop未マージ。

## Watcher整形後CI・Windows実機先行検証準備（2026-12-23）

- PR #8、commit ab0ee343d41a41af95e64e9dfc769862eaf7ab2d。通常CI run 51195376630全5ジョブ成功（fmt、clippy、Windows／Ubuntu／macOS各370件PASS、失敗なし）。coverage run 51195376500成功、370件PASS。PP-DIR-005-STOP-01〜03および既存drop後停止テストは全OSとcoverageで合格。
- Controller line 87.86%（692行中84未実行）、Watcher line 91.57%（83行中7未実行）、region 85.90%、function 100%。Watcherのline変化は整形による分母増加であり、新たな経路の実行ではない。raw全体line 51.71%（11780行中5689未実行）、region 48.77%、function 52.96%。branch未計測。単体テスト100%条件未達。
- IT-SPEC-001にWindows実機先行確認SR-UI-01-01〜03を記録。現行sample_minimum_application、metadata更新、タイトル、同一RootのOpenおよびDirty確認のUI実装と日本語リソースを照合済み。この既存サンプルはApplication payload、独自provider、保存世代を持たないため、通常保存のmetadata Dirty・キャンセル・承認して開き直し・保存ファイルSHA-256不変を先行検証し、他の成立条件は未実施として分ける。
- 本工程はCI結果記録・実機手順具体化のみ。製品・単体テストコードは変更しない。Windows実機での操作・SHA比較は未実施。develop未マージ。

## Windows実機先行検証・Dirty状態確認（2026-12-26）

- SR-UI-01-ENV-01：利用者のWindows環境で検証用worktreeのHEADがab0ee343d41a41af95e64e9dfc769862eaf7ab2dと一致。既存develop作業ツリーとは分離。
- SR-UI-01-ENV-02：sample_minimum_applicationのビルド・起動・日本語描画を利用者提供ログとスクリーンショットで確認。Vulkanのlayer manifest registry lookup警告あり、起動は成功。
- SR-UI-01-01：Project-Aの保存後、利用者提供SHA-256はproject.toml=644C7C896F89C7F4D4B4FA5508BA0BA7BC3A82BA1713E32FC7B0C50B28EE54F4、framework/framework_settings.toml=C7715C5A16BB2CCC3340BED8A48F7F398113637548472B86A0A594EEE331AC39。説明saved-01からdirty-01への変更・Dirty表示等の確認結果は利用者報告OK。SR-UI-01-01 PASS。SR-UI-01-02・03の実機Open・SHA比較は未実施。
- UI改善指摘：メニュー項目のセンタリングが見づらいとの利用者報告。項目名の左揃え・ショートカット欄の右揃えを改善候補として記録する。表示修正の詳細は未確定、今回のOpen検証と分離し、検証対象の製品コードは変更しない。
- 100%単体テスト条件およびIT-SPEC-001全体の合格は未達。develop未マージ。

## Windows実機先行検証・開き直し確認完了（2026-12-26）

- 対象commit ab0ee343d41a41af95e64e9dfc769862eaf7ab2d、Windows、sample_minimum_application、Project-A。SR-UI-01-01は前項でPASS。
- SR-UI-01-02 PASS：同一RootのOpenに対するDirty確認をキャンセル。説明dirty-01とタイトル末尾の*を保持（利用者確認）。project.toml、framework/framework_settings.tomlのSHA-256は両方とも基準値との比較PASS（利用者提供PowerShell出力）。
- SR-UI-01-03 PASS：同一RootのOpenで「保存せずに続行」を選択。説明saved-01へ復帰、タイトル末尾の*消失（利用者確認）。同じ2ファイルのSHA-256は両方とも基準値との比較PASS。SR-UI-01全3件PASS。
- 合格範囲は通常保存・Root正常時のmetadata Dirty、キャンセル、成功Openおよび上記2ファイルの不変性。IT-SPEC-001/001-02・001-04全体のPASSではない。Root異常、ApplicationやFramework設定の編集、Registry／Watcher／Event列、確定失敗、判断待ち、保存世代等の実機条件は未確認。残りは既存テスト仕様に従う。
- メニュー項目の揃えは別のUI改善候補として保留。製品コード・テスト仕様の変更なし。カバレッジ100%条件は未達、develop未マージ。

## Windows実機先行検証・Root消失／復帰（2026-12-26）

- 対象はSR-UI-01と同じcommit ab0ee343d41a41af95e64e9dfc769862eaf7ab2d、Windows、sample_minimum_application、Project-A。既存バックアップ配下でRootを削除せず名前変更・復元し、SR-UI-01の保存時基準値を継続使用。
- SR-UI-02-01 PASS：metadata説明dirty-02、未保存状態でProject-AをProject-A.root-offlineに変更。PowerShellでRootExists=False、OfflineExists=True。利用者は開いたProject・編集内容・Dirty保持の確認項目OKと報告。
- SR-UI-02-02：名前をProject-Aに復元。PowerShellでRootExists=True、OfflineExists=Falseを確認。復帰後のdirty-02と*保持は次工程の前提として提示（画面の個別出力なし）。
- SR-UI-02-03 PASS：同一Rootを開き直し、「保存せずに続行」で説明saved-01、Dirtyなしへ復帰。利用者確認項目OK、project.tomlとframework_settings.tomlのSHA-256比較はいずれもPASS。
- 確認範囲はRootの物理的消失・復帰を挟むmetadata保持および復帰後の通常Open。最小サンプルはProject Panel Providerを登録しないためHostのWatcher起動条件を満たさず、Root異常通知、Watcher・Registry・Event列、Application状態、アクセス不能、確定失敗、保存世代等は未確認。IT-SPEC-001全体の合格ではない。以降は既存APIを利用する状態保持・監視対応の検証Applicationが必要。製品APIや専用復旧機能を追加しない。
- 製品コード・単体テストコード未変更。単体テスト100%条件未達、develop未マージ。

## 状態保持・監視対応の実機検証Application設計案

- 目的：IT-SPEC-001の残存実機条件を、Kairi hostを実際に起動して観測する。既存の最小サンプルを改造せず、既存APIのみを使う検証専用example（仮名 `verify_save_recovery`）を1つ用意する。製品コード、公開API、自動復旧、独自Watcher、独自更新タイマーは追加しない。
- Applicationデータは1個の文字列（保存値saved／未保存値dirty）と通常保存の単一ファイルを用いる。Adapterと検証コマンド・event callbackの状態を共有し、既存ApplicationProjectAdapterのinspect/checkは非破壊、open_project_dataは読込・検証成功後にのみ状態を置換。意図的な確定失敗は状態置換前に返す。編集操作は既存UnsavedNotification::mark_unsavedを使用し、Framework metadataのDirtyとは分けて観測する。
- Project Panel Providerは固定のDirectoryノード1個（例：resources）を返し、既存application_project_panel経由でHost自身のWatcherを稼働させる。登録Resourceについては既存RegistryAccessのregister/find_by_reference/find_by_idを用い、ID・参照の記録は読取と明示操作に限定。再Open時にResourceを自動再登録して欠落を隠さない。通常変更はOS側のファイル作成・削除で発生させ、検証fixtureからrefreshを強制しない。
- 検証操作は既存Command／Menu／StatusHandleとProjectEvent callbackを使用する。必要最小限の編集、確定失敗の切替、Resource登録、状態確認を設ける。ログはAdapter呼出回数、active payload、Root、Registry ID/参照、ProjectEvent列を記録する。Opened callbackでpayloadの確定を直接観測する。Watcher個体の同一性・破棄タイミングなど公開APIから読めない項目は既存デバッガ／部品テストと分けて記録し、推測でPASSにしない。
- 現行コード照合：src/lib.rsのrefresh_application_project_panelはProvider・Panel ID・Registryを必要とし、DirectoryノードからWatcherを構築する。Root消失時のcanonicalize失敗でmatches=falseとなり、更新処理に到達すればWatcher開始失敗とPanel更新拒否が警告となる。src/project_directory_watcher.rsのOS error callbackは警告のみでrefreshしない。Root異常の型（src/resource_state.rsのResourceRoots::root_status/state）はあるが、このHost更新経路が消失／アクセス不能を分類して通知することは確認できていない。Rootのmetadata成功はread_dir成功と同義ではない。実機で異常通知が発生しない／分類できない場合はFAILまたは観測不能として記録し、fixtureによる分類・独自通知で製品の結果を代替しない。
- 検証は通常保存から開始し、保存世代・互換性判断待ち・Framework設定Dirty等は既存IT-SPEC-001の残条件として明確に残す。独立した検証プロジェクトと既存共通バックアップルートを用い、SR-UI-01の証拠は上書きしない。
- 次工程：承認後に既存IT-SPEC-001へfixtureの番号付きテストケース・観測手順を具体化し、実行用exampleを作成する。現工程は設計案の記録のみ、製品・テストコード未変更、100%条件未達、develop未マージ。

## 状態保持・監視対応Applicationの設計承認とテスト仕様具体化

- 利用者OKにより前項の最小構成設計を承認。IT-SPEC-001にSR-UI-03-01〜07を追加し、通常Resource変更、Root消失／アクセス不能、同一／別Rootの取消、確定失敗、同一Root Open、別Root切替と新旧Watcher通知、Close／終了を番号付けした。
- 検証データは専用SR-UI-03のA/B、payloadと登録Resource各1件。基準値は明示登録・保存後に取得し、試行ごとに初期化。外部変化をfixtureで補完しない。観測不能・再現不能・FAILを区別し、未観測の内部状態を合格扱いしない。元のIT-SPEC-001の残条件は維持。
- 今工程は設計承認記録・テスト仕様作成のみ。検証example・テストコード・製品コード未変更、全SR-UI-03未実施。次工程で既存APIを使用する検証用exampleを作成し、実機実行の準備を行う。単体テスト100%条件未達、develop未マージ。

## SR-UI-03 検証用example実装

- 承認済み設計／IT-SPEC-001のSR-UI-03-01〜07を参照し、examples/verify_save_recovery.rsを作成、Cargo.tomlへexample登録。既存サンプルとsrc製品コードは不変。既存ApplicationProjectAdapter、UnsavedNotification、Command、Menu、Status、ProjectEvent／ApplicationEvent、Project Panel Provider、RegistryAccessのみ使用。
- 通常保存のapplication/payload.txtを実データとして扱い、検査はread-only、確定失敗注入はactive payload置換前。保存値を明示操作で設定する。固定Directoryノードresourcesを返し、HostからのPANEL_REQUESTを記録するだけで、独自Watcher・強制refresh・Root判定／復旧は追加しない。登録は明示操作のみ、Open後のRegistry確認は読取のみ。Projectスコープの登録参照はregistered.txt（resources相対）。イベント、payload、確定試行／成功数、Registry参照を標準出力へ記録。
- テスト仕様にexample配置、実行方法、メニュー操作と観測限界を同期。PANEL_REQUESTはWatcher callback数ではない。Registryの次フレーム読取をOpened通知瞬間の直接観測とみなさない。元の合格条件は変更なし。現行作業環境にcargo/rustc/rustfmtなし、静的API照合のみ実施。PR CIのfmt／clippy／3 OS all-targetsビルド・全テスト待ち。実機SR-UI-03は全件未実施、100%条件未達、develop未マージ。

## SR-UI-03 検証用exampleのCI確認（2026-12-26）

- PR #8、commit 863ae08cbeca03bae83997c9249134f338b57e7d。通常CI run 51898745640全5ジョブPASS（fmt、clippy、Windows／macOS／Ubuntu各370件、失敗0）。各OSのログでexamples/verify_save_recovery.rsのテストハーネス起動（0 tests）を確認し、all-targetsコンパイル成立を確認。GUI本体の起動・手動操作は未実施。
- coverage run 51898745698成功、370件PASS。raw全体line 51.71%、region 48.77%、function 52.96%、branch未計測。単体テスト100%条件は未達。
- 次工程：Windowsの独立worktree SR-UI-03/sourceを該当commitに固定し、cargo run --example verify_save_recoveryで起動。SR-UI-01/02の成果を変更しない。標準出力を検証ルートに記録する。製品コード・テスト仕様未変更、develop未マージ。

## SR-UI-03 Windows実機検証・通常監視とRoot消失／復元（2026-12-29）

- 対象は検証worktree SR-UI-03/source のcommit 863ae08cbeca03bae83997c9249134f338b57e7d、verify_save_recovery。PC再起動後に同じ検証環境で再開。利用者提供ログは `SR-UI-03/run-20261228-233222.log`。
- A/Bの通常保存後のpayloadはsaved-A/saved-B、Registry IDはそれぞれresource-18f5719eb06825e4-1、resource-18f5730ab8e88098-2。両方のProjectスコープ参照はregistered.txt。各Projectの4ファイル（project.toml、application/payload.txt、framework/framework_settings.toml、resources/registered.txt）を保存後のSHA-256比較対象とした。
- SR-UI-03-01 PASS（実機観測範囲）：BからAをOpen、OPEN_ATTEMPT/OPEN_SUCCESS各1回、Opened時payload=saved-A、後続Registry読取でAのID/参照一致。外部からAのresources/watch-test.txtを作成・削除し、両方のPanel反映を画面で確認。既存登録・payload・Dirtyなしの状態を保持。A/Bの全8ファイルSHA-256比較PASS。Provider呼出回数はWatcher callback回数の直接観測ではない。
- SR-UI-03-02 Root消失試行 FAIL（異常分類・通知）：Aのpayload=dirty-A、metadata説明=dirty-meta-Aに編集、未保存のままRootをProject-A.root-offlineへ名前変更。OS側RootExists=False、OfflineExists=True。画面に旧A・dirty-A・Dirty・Registry ID・registered.txtが残る。提示されたログ抽出にはEDIT payload=dirty-A以降のRoot異常分類／通知やPanel更新要求がなく、消失時の利用者向け異常通知を確認できない。OS通知の有無と製品内部の原因は未特定。提示されたSR-UI-03イベント列に消失によるClosed/Openedなし。
- Root復元操作 PASS：Project-Aへ名前を戻しRootExists=True、OfflineExists=False。復元後の画面でProject-A *、dirty-A、metadata説明dirty-meta-A、AのRegistry ID表示、Open success/attempt=1/1、Fail Open=OFFを確認。保存を伴わない物理復元と旧編集表示の保持であり、Root異常通知のFAILを解消したものではない。復元後のRegistry実読取・保存ファイルSHA-256の再確認は後続試行で実施する。
- アクセス不能の独立試行は未実施。Watcher個体・session・owner別Dirtyの直接観測は未実施。SR-UI-03-02全体、IT-SPEC-001全体は未合格。Root異常通知の修正は未着手。次工程はSR-UI-03-03の同一Root／別Root Open取消の通常操作検証。製品コード・テスト仕様未変更、単体テスト100%条件未達、develop未マージ。

## SR-UI-03 Windows実機検証・Open取消と確定失敗（2026-12-29）

- 対象commit/実行ログ/通常保存の比較基準は前項と同じ。SR-UI-03-03-A/B（同一Root/別RootのDirty確認取消）では、取消後の画面で旧Project-A、dirty-A、Dirty表示、Open success/attempt=1/1、AのRegistry ID表示とresources/registered.txtを保持。ログはEDIT payload=dirty-Aの後にAのRegistry実読取2回があり、id_lookup_matches=true、Projectスコープ参照registered.txt。新規OPEN_ATTEMPT/OPEN_SUCCESS/Openedなし。全8ファイルSHA-256比較PASS。画面・イベント・保存内容の観測範囲PASS。metadata dirty-meta-Aは後続04-A/Bの画面で保持を確認（03各取消直後のプロパティ画面は未提示）。
- SR-UI-03-04-A/B（同一Root/別RootのOpen確定失敗）：Fail Open=ONで破棄承認。試行2はProject-A、試行3はProject-Bで、両方ともold_payload=dirty-A、OPEN_FAILED injected。各試行の画面でプロジェクトエラー「SR-UI-03 injected activation failure」を確認し、旧Project-A、dirty-A、dirty-meta-A、Dirty表示、AのRegistry ID表示、registered.txtを保持。Open success/attemptは順に1/2、1/3。失敗後の新規OPEN_SUCCESS/Openedなし。後続Registry実読取2回はAのID/参照一致（id_lookup_matches=true）。A/B全8ファイルSHA-256比較PASS。実機観測範囲PASS。
- Root復元後のRegistry実読取と保存内容不変も上記で確認。Root消失時分類・通知のFAILは継続。アクセス不能、内部Session・Watcher個体の同一性、owner別Dirtyは未確認。03/04の全内部条件およびIT-SPEC-001全体のPASSとはしない。
- 次工程：SR-UI-03-05、Fail OpenをOFFにしDirtyなAを同一Root Open、確定成功/header状態・保存内容を検証する。製品コード・テスト仕様未変更、単体テスト100%条件未達、develop未マージ。

## SR-UI-03 Windows実機検証・正常Openと監視対象切替（2026-12-29）

- 対象commit、実行ログ、通常保存の比較基準は前項と同じ。SR-UI-03-05（同一Rootの正常Open）：Fail Open=OFF、DirtyなAを通常Openし破棄承認。OPEN_ATTEMPT count=4、old_payload=dirty-A、OPEN_SUCCESS count=2、Opened 1回（Project-A、payload=saved-A、open=2/4）。画面でmetadata saved-meta-A、Dirtyなし、AのRegistry ID、registered.txtを確認。後続Registry読取はAのID/参照一致（id_lookup_matches=true）。実機観測範囲PASS。
- SR-UI-03-06-A：同一Root再Open後、外部からAのresources/watch-reopen-A.txtを作成・削除。画面で両方の自動反映を確認。saved-A、Dirtyなし、AのRegistry ID表示、open=2/4を保持。再Open後のPANEL_REQUEST count=21〜25は全てA。実機観測範囲PASS。
- SR-UI-03-06-B/C：AからBを正常Open。OPEN_ATTEMPT count=5、old_payload=saved-A、OPEN_SUCCESS count=3、Opened 1回（Project-B、payload=saved-B、open=3/5）。画面でmetadata saved-meta-B、Dirtyなし、BのRegistry ID、registered.txtを確認。後続Registry実読取2回はBのID/参照一致（id_lookup_matches=true）。旧Aにwatch-old-A.txtを作成してもBの画面に混入せず、Bにwatch-new-B.txtを作成・削除すると画面に自動反映。両検証ファイル削除後もsaved-B、Dirtyなし、BのRegistry ID表示、open=3/5を保持。B切替後のPANEL_REQUEST count=26〜30は全てB。実機観測範囲PASS。
- A/Bの全8保存ファイルSHA-256比較PASS。通常Openだけで保存済みApplication/metadata/Registry状態と監視動作への復帰、別Root切替を実機で確認。ただしProvider要求の対象Rootと表示の観測は、旧Watcherの通知停止・個体破棄／新規構築、旧検証結果の競合隔離、Opened瞬間のRegistry/sessionを直接証明しない。これらの内部条件は未確認。
- Root消失時異常通知FAIL、アクセス不能試行未実施、owner別Dirty未確認は継続。次工程はSR-UI-03-07（Close／終了の取消と承認）。製品コード・テスト仕様未変更、単体テスト100%条件未達、IT-SPEC-001全体未合格、develop未マージ。

## SR-UI-03 Windows実機検証・CloseとOS終了要求（2026-12-29）

- 対象commit 863ae08cbeca03bae83997c9249134f338b57e7d、前項の継続試行。SR-UI-03-07-A（Close取消）：AのOpen試行6成功、open=4/6。dirty-A、dirty-meta-A、Dirty表示、AのRegistry ID、registered.txtの保持と未保存確認画面を利用者提供画面で確認。取消後にProjectを維持。画面上PASS。
- SR-UI-03-07-B（Close承認）：Project名/Dirty表示消失、Registry表示「-」、Panel空、Application起動維持、open=4/6。ログにはCloseRequested合計3件とClosed 1件（root=None、open=4/6）があり、取消/承認操作との各要求の厳密な対応は未確定。検証Applicationのpayload表示dirty-AはClose後も残るが、次のOpenでsaved-Aへ復帰。画面・Closedの観測範囲PASS。07の保存ファイル最終SHA-256比較は未実施。
- SR-UI-03-07-C FAIL（OS終了要求経路）：AへのOpen試行7成功（open=5/7、saved-A）、Registry読取一致、EDIT payload=dirty-A後にウィンドウ右上の×で終了。利用者は未保存確認画面が一切なかったと回答、終了直前タイトルの*は未確認。ログには eframe::native::wgpu_integration Received WindowEvent::CloseRequested、eframe::native::epi_integration Closing root viewport (ViewportCommand::CancelClose was not sent)、LoopExiting、eframe window closed。EDIT以降のSR-UI-03 APPLICATION_EVENT/PROJECT_EVENT/保存ログなし。
- ソース照合：該当commitのexamples/verify_save_recovery.rs 286〜293行ではpayload変更時にunsaved.mark_unsaved()を呼んだ後EDITログを出す。src/lib.rs 1992〜2017行の既存request_exitはApplicationEvent::CloseRequested、project_close(false)、PendingDirtyAction::Exit、Closing/ViewportCommand::Closeの経路を備える。3014〜3049行に既存Dirty確認と承認/取消。1964〜1971行と2334行はrequest_exitを呼ぶが、3228行以降のFrameworkHostのeframe::App実装にはネイティブclose_requestedの取込やCancelClose送信がない。最新feature/open-commit-dirtyのsrc/lib.rsも同一blob 00727b5359e3d13d4f88b2bc5b5e17c8762774a0。OS終了要求がFrameworkの共通終了経路を経ない実装欠落とログが整合する。終了直前の内部Dirty値は直接観測していない。
- 修正候補（未承認）：ネイティブ終了要求を許可前に捕捉し既存request_exit/Dirty確認へ委譲し、承認済み終了と未承認要求を区別して再入・重複イベントを防ぐ。専用の別確認ダイアログや公開APIを追加しない。既存メニュー終了は実機未確認。SR-UI-03-07-Dは保留し、修正設計・テスト仕様は別工程で承認後に確定。Root消失時異常通知FAILも継続、アクセス不能試行・内部状態は未確認。製品コード・テスト仕様未変更、単体テスト100%条件未達、develop未マージ。

## OS終了要求の修正方針承認・設計とテスト仕様（2026-12-29）

- 利用者A案承認：root viewportのOS終了要求を既存request_exit/共通Dirty確認へ統合する。基本仕様のApplication lifecycleとDirty確認契約は変更しない。公開API・独自確認画面・復旧機構は追加しない。
- Application-level Public I/F 設計 §4に終了要求の共通化を追加。既存PendingDirtyAction::Exitを確認待ちに利用し、終了許可済みの識別だけを最小限追加する方針。受理した1回の終了要求に対するApplication Event/Close指示の重複、許可済みOS要求の再取消を防ぐ。既存ProjectEvent::CloseRequested契約は変更しない。別のOpen/Close判断待ちを上書きせず、判断完了後に再要求する方針とした（設計レビュー対象）。eframe/egui 0.34.3の具体的なhook/API動作は実装前照合対象。
- Application-level Public I/F テスト仕様にAPP-EXIT-UT-01〜08を追加（OS要求判定、Projectなし/Clean、owner別Dirty/未同期通知、取消/再要求、承認、重複、許可済み経路、別判断待ち）。SAVE-RECOVERY結合テスト仕様にSR-UI-03-07-A〜Gの再試験、メニュー/Alt+F4も含む経路別検証、ファイル不変性とEvent回数を追加。既存条件を緩和しない。
- 設計・テスト仕様のみ更新。番号付き自動テストコードは未作成、製品コード未変更、実機再検証未実施。次工程は設計/テスト仕様確認後の自動テストコード作成と失敗確認、その後に実装。Root異常通知FAIL等は別の未解決事項として維持。単体テスト100%条件未達、develop未マージ。

## APP-EXIT-UT 自動テストコード先行作成（2026-12-29）

- 利用者OKによりA案の設計/テスト仕様を確認。製品実装の前にAPP-EXIT-UT-01〜08を `src/application_exit_tests.rs` に作成し、lib.rsにcfg(test) module宣言のみ追加。既存製品ビルド経路、公開API、既存終了処理は未変更。
- 固定versionの根拠：emilk/egui tag 0.34.3、crates/eframe/src/epi.rs（App::logic、Frame::_new_kittest）、crates/eframe/src/native/epi_integration.rs（rootのclose_requestedをApp::logic/UI後のCancelCloseで判定）、crates/egui/src/data/input.rs（ViewportEvent::Close）。App::logicはUIを描画しない場合にも呼ばれるため、次の製品実装ではroot終了要求の取り込みに使用予定。
- テストは実際のFrameworkHost、Controller、EventDispatcherを使用するheadless fixtureで、人工的なviewport inputをApp::logicへ与え、既存request_exit/Alt+F4/Dirty UIとcommand・event・状態を検証する。候補Open判断待ちはUI状態を設定し、実際のOSウィンドウや保存ファイルは生成しない。OS終了・実Watcher・保存内容不変性はSR-UI-03-07の再実機試験で確認する。既存Project CloseRequested契約は変更しない。
- 現環境にcargo/rustc/rustfmtなし。固定version APIと既存ソースの静的照合まで実施、自動テストのコンパイル・fmt・実行は未確認。PR CIで修正前の回帰テストの失敗（RED）を確認後、製品コードを修正する。100%条件未達、Root消失通知FAILは別課題、develop未マージ。

## APP-EXIT-UT 修正前CI・RED確認（2026-12-29）

- 対象commit 4c1da2ba1b51878088cdf0f8a13e86ef2151cc14、PR #8。通常CI run 52408553215、Windows/macOS/Ubuntuいずれもライブラリ・exampleビルド成立、crate単体テスト84件中77 PASS/7 FAIL。clippy成功。後続テストターゲットはcrate単体失敗により未実行。
- APP-EXIT-UT-01/02/03/04/06/08は全3 OSおよびcoverage runでCancelClose期待1/実際0となり、未実装のroot viewport終了要求捕捉を再現。04は既存確認取消後の再要求で失敗。07は許可後の共通終了入口の再要求でClose指示期待0/実際1、再入抑止欠落を再現。05（既存メニュー経路のDirty破棄承認）は全環境PASS。既存crate単体76件PASS。テストコンパイル失敗やfixture操作不成立ではなく期待する製品の不具合によるREDを確認。
- coverage run 52408553351も同じ7件FAILにより計測完了前に中断。新規coverage値なし、100%条件未達。fmtはsrc/application_exit_tests.rsのmethod chain折返しとsrc/lib.rsのmodule宣言順の2箇所でFAIL。同ログのrustfmt指示どおり整形のみ修正、テスト条件・製品動作は変更しない。整形修正後のCIは未確認。
- 次工程：承認済みA案に基づき、App::logicでroot終了要求を捕捉し、未許可要求のCancelClose、既存request_exitへの統合、確認待ち/別操作待ち/許可済みの重複抑止、終了確定の一元化を製品実装する。実装後に全CI・coverage・Windows実機再試験。Root異常通知FAIL等は別課題、develop未マージ。

## APP-EXIT-UT 製品実装（2026-12-30）

- 利用者OKにより承認済みA案の製品実装を実施。修正前REDを確認済みのAPP-EXIT-UT-01〜08は変更しない。
- FrameworkHostの `eframe::App::logic` でroot viewportの未許可Closeを捕捉してCancelCloseを発行し、既存 `request_exit()` に委譲する。共通入口で未保存通知を同期し、既存のDirty確認を再利用する。確認待ち・別判断待ち・許可済みの重複要求を受理しない。
- `ProjectUiState` に終了許可済みboolのみ追加。Project Close成立後の終了確定を `finish_exit()` に一元化し、Closing/Close指示の再入を抑止する。既存Project Close契約、公開API、確認画面は変更しない。API Reference §10にeframe上の捕捉位置とEvent順序を追記。
- 本時点は実装・静的照合のみ。CI（fmt/clippy/build/test/coverage）およびWindows実機SR-UI-03-07の再試験は未確認。100%条件未達。Root異常通知FAILは別課題として維持し、developへのmergeは行わない。

## APP-EXIT-UT 修正後CI・GREEN確認（2026-12-30）

- PR #8、commit 2b0faac208d506fdfa2fcad2a8c007d7533a8cf6。通常CI run 52589484538の5ジョブ合格。fmt/clippy成功、Windows・Ubuntu・macOSのライブラリ／Step 1 sampleビルド成功、全テスト各378件PASS、失敗・ignoreなし（crate内84件、APP-EXIT-UT-01〜08各8件PASS）。修正前の7件REDからGREENへ移行を確認した。coverage run 52589484576も全378件PASS、計測・JSON出力・artifact upload成功（artifact 18171884366）。
- raw全体coverageはline 53.40%（11792行中5495未実行）、region 50.38%、function 55.48%。lib.rsはline 16.66%（3020行中2517未実行）、region 17.33%、function 17.89%。branch未計測。全体100%条件は未達。
- 計測対象commitのlib.rsとUncovered Linesを直接照合。request_exit（1997〜2022）、App::logic（3243〜3252）、Dirty破棄承認のExit分岐（3051〜3054）には未実行行の記載なし。finish_exit（2025〜2038）の防御的早期return（2032行）に未実行あり。他の既存未網羅を含み、分岐網羅100%や変更行coverage100%とは判定しない。
- 次工程は承認済みSR-UI-03-07-A〜GのWindows実機再検証（修正前ログ・基準ファイル保全、×のDirty取消／承認を優先）。Root異常通知FAILは別課題のまま。CI成功を実OS終了・ファイル不変性・内部Watcherの証明とは扱わない。製品コードとテストは本工程で変更しない。develop未マージ。

## SR-UI-03-07 Windows実機再検証（2026-12-30〜31）

- 対象製品commit 2b0faac208d506fdfa2fcad2a8c007d7533a8cf6。旧SR-UI-03と分離した D:\WORKPLACE\M1SH\DEV\Backups\workflow-ide-framework\SR-UI-03-EXIT のworktreeでHEAD一致、tracked変更なし、verify_save_recoveryのビルド成功（1m24s）。A/B各4ファイルと基準CSVの新Root参照・SHA-256一致を確認。初回準備再実行は既存ディレクトリ検出で安全に停止した。旧基準との別途照合出力は未提出。
- 07-C：×初回でDirty確認表示、確認待ち中の重複×、取消、再要求と再取消を確認。Project-A、dirty-A、dirty-meta-A、タイトル*、Registry、open=1/1を維持。Application CloseRequested 2、Closing/Closed 0、追加Open/Saveなし、A/B SHA-256 8件PASS。Cの終了処理前に証拠logを別名保全する手順を案内し利用者OK。07-D：新runで×→破棄承認、Application CloseRequested 1、Project CloseRequested 2、Closed 1→Application Closing 1→eframe window closed、追加Open/Saveなし、8件PASS。
- 07-E1（Fileメニュー）/E2（Alt+F4）：取消後も編集維持、再要求→破棄承認で正常終了。各Application CloseRequested 2、Project CloseRequested 3、Closed 1→Closing 1、追加Open/Saveなし、各8件PASS。
- 07-F1（Clean A）/F2（Projectなし）：確認なし終了。各Application CloseRequested/Closing 1、F1 Project CloseRequested/Closed各1・Open 1、F2 Project Event/OPEN_ATTEMPT 0。ClosedはClosingより前。Saveなし、まとめた8件SHA-256 PASS。
- 07-G1（Close Dirty確認）/G2（Open Dirty確認）：確認待ちの×で既存判断を上書きせず、承認後にG1はProjectのみClose、G2はBへ切替（open=2/2、saved-B、BのRegistry）。最終×のみApplication CloseRequested/Closing各1、Project Closed 1、意図しないSave/追加Openなし、まとめた8件PASS。
- 07-A/B：別々のClose要求で取消時Aの編集/Dirty/Registry保持、承認時のみProject Close・Registry/Panel解除・Application起動継続。Project CloseRequested 3、Closed 1、最終×でApplication CloseRequested/Closing各1、追加Open/Saveなし、8件PASS。
- 07-G3：既存fixtureのコピーProject-B-G3のframework_settings.tomlだけを退避し、FrameworkSettingsOpen::MissingUseDefaultsから実際のNeedsOpenDecisionを再現。Clean Aで候補検査中の×を拒否し、判断取消後にAを維持して正常終了。候補INSPECT/CHECKあり、OPEN_ATTEMPT/OpenedはAの1回のみ、Application CloseRequested/Closing各1、Project Closed 1、Saveなし、元A/B SHA-256 8件PASS。Application固有の互換性/整合性異常による判断は未実施。既存fixtureはCompatible/Consistentを返すため、共通pending_open経路の検証に限定する。
- 以上のA/B/C/D/E1/E2/F1/F2/G1/G2/G3の11実機試行は利用者の画面操作報告・提示Eventログ・保存基準比較の観測範囲でPASS。内部Watcher個体・全ownerのDirtyを直接観測したとは扱わない。証拠は利用者のSR-UI-03-EXITのrun-07-*.log、baseline-A/B.csvおよびチャット提出結果。Root異常通知FAIL、アクセス不能、SAVE-RECOVERY全体の未検証範囲、単体カバレッジ100%未達は継続。develop未マージ。

## Open判断画面の表示不足（2026-12-31、別改善課題）

- 07-G3で利用者が指摘。現行画面は「プロジェクトの確認が必要です」と汎用説明のみで、現在Project-Aを表示するタイトルと候補Project-B-G3の区別、実際の判断理由（Framework設定欠落）が提示されない。対象・理由を確認できず復旧承認の誤操作につながり得る。終了要求抑止の合否とは分離する。
- 改善候補（未承認）：既存pending_openのProjectContextとProjectOpenResultを表示元に、候補Project名・Root、および実際の判断理由を明示する。既存確認画面とOpen契約を維持し、追加の管理状態・復旧機構・公開APIを設けない。要件・表示設計・番号付きテスト仕様は別工程で確認後に確定する。製品コード未変更。

## Open判断画面の要件承認・表示設計（2027-01-01）

- PR #8（feature/open-commit-dirty）のHEAD `929ab1e28656847d7f2dcfa8cf198aba3e4d0f22` を基準に再確認。SR-UI-03-07の11/11 PASSは前項の実機観測範囲に限定して維持する。
- 利用者がA案（既存判定結果の表示改善）およびOPEN-UI-REQ-01〜07と補足方針を承認。続行文言は「続行して開く」。候補Project名・Root・全判断理由を表示し、Open不可時は理由を明示して続行を無効化する。表示順はFramework → Application → Resource。日本語・英語の既存Localizationに対応する。
- Save ID不一致時のB案を利用者が承認。通常は不一致の説明、詳細展開に双方のSave IDを表示する。Framework設定内容異常・Resource操作記録異常のreason、未完了Resource操作のoperation_id/kindも展開可能な詳細に置く。初期折りたたみ・非永続化・詳細のない項目は非表示・Applicationのreasonは通常表示。詳細操作は判定と既存処理に影響しない。
- 最新ソースで `pending_open` の候補context/result、4つの判定分類、`open_can_continue()`、既存Localizationを照合。Resource操作Pending/Invalidを分離して8種類の判断理由とする。ControllerのFramework設定選択を照合し、Missing/Invalid/SaveIdMismatchの全3状態で続行時の既定値使用を表示する。既存判定・確定・取消・Dirty・終了処理・公開APIを変更しない。
- [Application / Project仕様 §2.12](../../docs/ja-JP/02_仕様/02_Application_Project.md)に承認済み要件を反映し、[Open判断画面 表示設計](../../docs/ja-JP/02_仕様/02_Application_Project_Open判断画面_表示設計.md)を新設、仕様目次へ登録。本段階は文書のみの更新で、製品コード、Localization resource、テスト仕様・テストコードは未変更。HLDocS全体の規約検証は未実施。
- 現在の次工程：番号付きテスト仕様・テストケース作成（未着手、確認後に進行）。Application固有の互換性・整合性のWindows実機検証、Root消失時異常通知、アクセス不能、100%カバレッジ、SAVE-RECOVERY全体の残存検証は未完了。developへmergeしない。

## Open判断画面の番号付きテスト仕様（2027-01-01）

- 利用者のOKにより表示設計確認を完了し、PR #8 HEAD `316cd0013f7b93aaf2a58f09d789391cd5ccda93` の最新仕様・ソース・既存テスト仕様を基準に[Open判断画面 テスト仕様](../../docs/ja-JP/04_テスト仕様/02_Application_Project_Open判断画面_テスト仕様.md)を作成、ドキュメント目次に追記した。
- OPEN-UI-UT-01〜22（単体・headless UI）とOPEN-UI-IT-01〜08（Windows実機）の計30番号。OPEN-UI-REQ-01〜07のTraceabilityを記載。4軸（Framework 4×互換性3×整合性3×Resource 3）の108代表組合せ（正常1、判断待ち107、続行可能47・不可60）を網羅し、reason/handled/can_recover、各詳細、全6操作種別、日英、多理由、既存Open／取消／終了／Dirtyの回帰は別条件で検証する。
- 既存のController/Adapterテスト、APP-EXIT-UT、SR-UI-03-07を置き換えない。既存verify_save_recoveryのAdapterはCompatible/Consistentを返すため、Application固有の判断には後続の検証用fixtureを必要とする。Windows実機証拠はTempではなく OPEN-UI 専用Backup配下に隔離保全する。
- 既存設計・製品コード・Localization resource・テストコードは変更しない。テストは全件未実施、HLDocS規約全体の検証は未実施。次工程は本テスト仕様承認後の番号付き自動テストコード作成と修正前RED確認。100%カバレッジ、Root異常通知、アクセス不能、SAVE-RECOVERY残存検証は継続課題。developへのmergeは行わない。

## Open判断画面の自動テストコード先行配置（2027-01-01）

- 利用者のOKによりPR #8 HEAD `f80cd7ea515f7f14a53e048ba6c7aa642c5f1f14` のテスト仕様を基準に、`src/open_decision_ui_tests.rs` にOPEN-UI-UT-01〜22の22番号を配置。lib.rsは `#[cfg(test)]` のmodule宣言だけ追加し、製品処理、公開API、Localization resource、既存テストは変更しない。
- 候補名・絶対Root（保存世代含む）・8理由・技術詳細・日英・108代表組合せ（正常1／続行可能47／拒否60）、実Controllerによる正規候補のOpen／取消・終了承認抑止・Dirty回帰を番号別に構成。UT-13は独立期待値で全組合せを処理し、該当する失敗番号を集約する。実FrameworkHostのegui描画とpointer操作を観測し、Adapterの確定呼出／Event、旧状態、A/Bのファイル一覧・内容を照合する。
- テスト専用の子processごとにlocaleと設定領域を隔離する。相対Rootの基準ディレクトリ取得不能はUnixで再現を試みる。Windows同条件は未実施であり、必要に応じて試験可能な内部境界を検討する。実機の証拠・比較基準は既定のBackups配下とし一時テスト領域と区別する。
- テスト仕様 §7.1を追記。現時点でローカルRust toolchainが利用できないためコンパイル・fmt・clippy・RED確認・coverage未実施。新規テストの実行合否はすべて未確認、Windows実機8番号未実施。次工程はテストコードの実行可能性確認と修正前REDの識別（既存回帰PASSは許容）であり、製品表示の実装はまだ行わない。100%カバレッジ未達、Root異常通知、アクセス不能、SAVE-RECOVERY残存検証を維持。develop未マージ。

## Open判断画面の修正前テスト（RED、2027-01-01）

- 利用者承認によりPR #8 HEAD `6fb2d0260b54ac574c78bc5cc30c6e6094dab962` のCIを調査。[Step 1 Framework Sample #1392](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53085205431) の Windows/Linux/macOS 各job（164383883980/164383883661/164383883952）でFramework library・sample build成功、library test 106件中86 PASS・20 FAIL。既存84件と新規UT-17・18がPASS。新規UT-01〜16、19〜22の20番号は実画面の候補・Root・定型理由・詳細の未実装による期待値不一致を確認した。環境／fixture失敗をREDに算入していない。
- UT-13は各jobの失敗IDを全108組合せの独立期待表と照合。正常1件PASS、判断画面107件（続行可能47・不可60）RED、失敗ID全107件が3 OSとcoverage jobで一致。最初の欠落理由を各失敗で確認。途中停止による後続枝条件の未到達は維持する。
- fmt job 164383883985 は新規テストだけの整形差分66 hunk、clippy job 164383884044 は未使用doc comment 22件でFAIL。実CIが示したrustfmt差分を各hunkの元行と一致確認のうえ適用し、macro呼出直前の番号付きコメントのみ通常コメントに変更する。期待値・テスト分岐・製品挙動に手を加えない。再CI結果未確定。
- [Open commit coverage verification #32](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53085205428) job 164383883717 でも86 PASS・20 FAIL。測定ステップが停止しcoverage report・artifactなし。100%未達は継続。後続integration testとWindows実機8番号、UT-03/16 Windowsのパス取得不能等未観測条件をPASSとして扱わない。
- テスト仕様 §7.2に記録。次工程は再CIのfmt・clippyおよび同RED再現の確認、その後利用者承認により製品表示実装。Root消失時異常通知、アクセス不能、SAVE-RECOVERYの残存検証は別課題。develop未マージ。

## Open判断画面の再RED確認完了（2027-01-01）

- テスト・記録のみの修正commit `18a90f90df75a724d16f46f0a76a43b12990b6ec` の [Step 1 Framework Sample #1393](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53140703568) を確認。fmt job 164557580339、clippy job 164557580625 PASS。Windows/Linux/macOSのbuild成功、各library test 86 PASS・20 RED。UT-17/18以外の20番号が初回と同じ未実装表示で停止し、UT-13の107失敗IDも全件一致。
- [Open commit coverage verification #33](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53140703508) job 164557580024も86 PASS・20 RED、同一107失敗ID。coverage reportは未出力。テスト仕様 §7.2.1へ反映。静的チェック由来の失敗解消と先行RED再現を完了した。次工程は利用者承認後の製品表示実装。未到達枝条件、Windows実機8番号、100%カバレッジ、Root異常通知、SAVE-RECOVERY残存検証は維持。develop未マージ。

## Open判断画面の製品表示実装（2027-01-01）

- 利用者の承認により、先行RED再現済みのPR #8 HEAD `9b7a2e4c7d83f5207514d0e61f2fc2eee102d6a0` を基準にOPEN-UI-REQ-01〜07の承認済み表示設計を実装。候補context/resultを表示元に、8種類の通常理由と非空Application reason、Framework既定値使用、Open不可、技術詳細を表示。Save ID双方とResource操作ID・6種の種別を展開時に表示し、journal payloadは表示しない。
- `src/lib.rs` のみでprivate描画処理・Root表示解決・理由別UI開閉状態を実装。新規判断時に詳細とスクロールを初期化、続行／取消時に開閉状態を破棄。候補の実Root、判定結果、`accept_open` / `discard_pending_open` / Dirty / Exitの契約は変更しない。Dialogの本文をスクロール可能とし、不可説明・操作ボタンを外側に配置。日英の既存Localizationに25 keyを追加。旧keyは保存する。
- 表示設計 §8.1に実装対応を追記。既存テスト（OPEN-UI-UT-01〜22、APP-EXIT-UT等）の期待値・コードは本変更で変更しない。変更対象はUI、Localization、表示設計、WorkLogのみ。ローカルRust toolchainなしのためCIでfmt/clippy/全テスト/coverageを確認する。実装後のGreen、Windows実機8番号、100% coverageは未確定。Root異常通知・SAVE-RECOVERY残存検証は別課題。develop未マージ。

## Open判断画面の実装後先行CI・整形修正（2027-01-01）

- 実装commit `bdc8bdc607d431089f0e8d21f02fcbd857f965bd` の [Step 1 Framework Sample #1395](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53147254762) の Windows（164578200491）、Linux（164578200500）、macOS（164578200516）でライブラリ・sampleのビルドと全テスト400/400 PASS（library 106、integration 294）。OPEN-UI-UT-01〜22の22番号すべてPASS、UT-13の全108組合せPASS。UT-03/16のWindowsパス取得不能枝条件は未実施。期待値・テストコード不変。
- Clippy job 164578200353 PASS、fmt job 164578200551 はlib.rsの改行位置2 hunkだけFAIL。元行に一致するCIのfmt出力を適用する。整形後の再CI未確認。
- [Open commit coverage verification #35](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53147254737) job 164578199927 は400/400 PASS、artifact 18403983675を出力。全体行55.35%（11963行中5341未実行）、region52.45%、function57.77%、lib.rs行24.19%。計測ソースlib.rsの追加表示関数1250〜1438は未実行行一覧への記載なし。分岐は未計測、全体100%未達。テスト仕様 §7.3へ反映。実機8番号、Windows取得不能枝条件、Root異常通知、SAVE-RECOVERY残存検証は今後の課題。develop未マージ。

## Open判断画面の整形後CI確認・補完テスト設計（2027-01-01）

- PR #8 HEAD `e309905fada3f81cd8ae3148288dc20b30df979a` の[Step 1 #1396](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53147898900) と[Coverage #36](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53147898975) を照合。3 OSとcoverage jobで各400/400 PASS（library 106、その他294）、OPEN-UI-UT-01〜22は22/22、UT-13は108組合せPASS。fmt/Clippy PASS、両workflow success。UT-03/16のWindows実環境での基準取得不能枝条件は未実施。
- coverage artifact 18405316519のLLVM JSONを確認。全体line 55.37%（6625/11966、5341未実行）、region 52.46%（5963/11367）、function 57.77%（695/1203）。lib.rs line 24.26%（775/3194）。新設表示関数1250〜1438行のfile集約未実行region-entryなし、関連防御経路1792、3350、3357行の実行数0を確認。branch/MC/DCは総数0で未計測。全体100%要求は維持する。
- [Open判断画面テスト仕様](../../docs/ja-JP/04_テスト仕様/02_Application_Project_Open判断画面_テスト仕様.md) §7.4へCI・coverage証拠、§7.5へOPEN-UI-COV-001〜006の補完設計を追記した。privateパス解決の制御、日英取得不能描画、3か所の内部防御経路、小さいviewportのスクロールと新候補の初期位置を対象とする。内部防御テストは外部契約と区別し、到達不能候補のために製品test hookを追加しない。
- 次工程：利用者の補完設計承認後、追加テストコードの作成と3 OS再実行。製品コード、既存テスト期待値・Localization・既存CIには今回変更なし。分岐のnightly計測可否、全体未実行行のmodule別計画、Windows実機8番号は別工程。Root異常通知、SAVE-RECOVERY残存検証、100%未達を維持。develop未マージ。

## Open判断画面の補完テストコード配置（2027-01-02）

- 利用者承認によりPR #8 HEAD `ceef020d38194ab5e68cf3ae6cf6aa7925470007` のテスト仕様§7.5に従い、`src/open_decision_ui_tests.rs` へOPEN-UI-COV-001〜006の6番号を追加。UT-01〜22の処理・期待値はそのまま維持。製品コード、公開API、Localization resource、CI設定の変更なし。
- COV-001/002はprivate Root表示境界を使用して日英・失敗注入・Windows drive-relative等を検証。COV-003〜005は候補ContextやHost依存の欠落をテストfixture内でのみ構成し、旧Project／Dirty／Event／Adapter呼出／保存ファイルを比較する。
- COV-006は日英×2 viewport×続行可否を実egui描画・MouseWheel・pointer操作で検証し、長文の各描画行とclip rect、詳細展開、固定操作、同一／別候補再検査後の初期位置を確認する。IT-05のWindows実画面やWindows cwd消失の代替ではない。
- テスト仕様§7.5を承認済みとし§7.6へ配置情報を追記。Rust toolchainが作業環境にないため次工程でCIのfmt/clippy/全テスト/coverageを確認する。配置6番号は実行結果未確認。全体100%未達、branch未計測、実機OPEN-UI-IT-01〜08未実施、Root異常通知、SAVE-RECOVERY残存検証、develop未マージを維持。

## Open判断画面の補完テスト初回CI・診断追加（2027-01-02）

- `d0bfa4f2e3f4b3b4a2be898013970e8c131114fd` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53156839554) と [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53156839585) で各library 111 PASS/1 FAIL。Windows/Linux/macOS/coverageでCOV-001〜005すべてPASS、COV-006 FAIL。既存OPEN-UI-UT-01〜22 PASS。Clippy PASS、fmtは追加テスト3 hunkの整形差分のみFAIL。
- COV-006は両言語・全3 OSとcoverageの実ログで同じCancelの完全可視位置取得失敗（旧2270行None unwrap）。初回停止のため後続条件未評価。製品不具合またはheadless観測条件の問題の区別は未確定。期待値は維持して8条件を独立実行し、body clip・action glyph bounds/clip/elidedの診断を追加した。fmtの報告差分も反映。製品コードは変更しない。
- coverage report未生成（テスト失敗のため）。テスト仕様§7.6.1追記。再CI結果待ち。Windows実機OPEN-UI-IT-01〜08未実施、branch未計測、全体100%未達、Root異常通知、SAVE-RECOVERY残存検証、develop未マージ維持。

## Open判断画面COV-006の8条件再CI・原因切り分け（2027-01-02）

- `ddea803387c79a65e0fdeafb208c247d232af72d` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53157549367) と [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53157549360) の4 jobで同結果。COV-001〜005、UT-01〜22 PASS、COV-006 FAIL、library 111/112。COV-006は1400×1000の4条件FAIL（操作shapeなし）、640×480 en-USの2条件PASS、ja-JPの2条件FAIL（R03短縮期待値と全文galleyの完全一致不成立）。
- 小画面ja-JPのCOV-006独立期待値を承認済み表示設計§4とLocalization正本の全文へ修正。大画面はegui 0.34.3のWindow既定高さ420、前frame内容サイズへのResize拡張、ScrollAreaが現在の親領域を消費する仕様と診断clipが整合。第4frameから後の可視化・再描画要求を確定するため、最大24 frameの無入力計測を追加し元の第4frame判定は維持する。
- テスト仕様§7.6.2と診断コードを更新、Clippy PASS、前回fmt報告2 hunk反映。製品コードは未変更。再CIで原因確定後、表示修正の必要性・方針を利用者確認。coverage report未生成、全体100%未達、Windows実機8番号未実施、develop未マージ。

## Open判断画面COV-006レイアウト原因特定・修正案（2027-01-02）

- `9c578784e839e60e79987ead426a3289567d2293` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53164302125) と [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53164302005) で3 OS/coverageのログ一致。COV-001〜005・UT-01〜22 PASS、COV-006のみFAIL、111 PASS/1 FAIL。fmt/Clippy PASS。日英640×480は4条件全PASS、日本語期待値修正成立。
- 1400×1000では続行可で第17frame、不可で第11frameに初可視。frame4 FAIL、frame3以降root repaint_delay=Duration::MAX。Windowの前frame内容高による増大（30/48 points/frame）と本文による領域占有を実測。強制的にframeを進めなければ当該dialog単独での回復は保証されず、固定操作領域の確保不備を原因と判定。実機での遅延秒数は未確定。
- 表示設計§8.2にA案（実Window内のfooter先行確保、残りを本文、現行判定契約維持）を推奨案として記録、B案（単独の再描画追加）は非推奨。テスト仕様§7.6.3へ証拠、§7.7へCOV-006維持と新規COV-007案を記録。利用者の承認待ちでありCOV-007テストコード、製品コードの変更なし。
- 全体100%未達、branch未計測、実機OPEN-UI-IT-01〜08未実施、Root異常通知、SAVE-RECOVERY残存検証、develop未マージを維持。

## Open判断画面のA案確定・補完テスト先行配置（2027-01-02）

- 利用者のA案承認を受け、PR #8 HEAD `a96dd8b2417ea0ed77476ac58b0029df16013ccc` を基準に表示設計§8.2を承認済みへ更新した。本文とは別の操作領域を先行確保し、実Window内の残余を本文に割り当てる。B案単独は不採用。
- テスト仕様§7.7を確定し、`src/open_decision_ui_tests.rs` へCOV-006の初期同時可視性判定を追加（第4frame基準・既存全行／状態比較は維持）。COV-007-A（同一詳細展開済み候補のviewport拡大・縮小、4条件）、B（短文の操作同時可視・不要スクロール／間隔、8条件）の計12条件／OSを実egui描画・実pointerで観測する。Bの空白と移動量のstyle基準はテスト許容値。製品固定値を新設しない。
- 追加テスト配置を先行し、製品コード・Localization・公開API・既存CI・developは変更しない。ローカルRust toolchainなし。次にCIでRED／既存回帰／検証側不備を区別し、結果を確認してから表示修正の承認を得る。
- 全体100%未達、branch未計測、Windows実機OPEN-UI-IT-01〜08未実施、Root異常通知、SAVE-RECOVERY残存検証、develop未マージを維持。

## Open判断画面のCOV-006/007先行RED確認（2027-01-02）

- `4c16afc521ba662714e9a8475cdb6ca6a5331457` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53166227643) と [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53166227539) でWindows/Linux/macOS/coverageの4 jobの実ログが一致。各library 111 PASS / 2 FAIL。UT-01〜22・COV-001〜005 PASS。
- COV-006は4/8 PASS（大画面4条件FAIL）。COV-007-Aは0/4（全条件で初期小画面と縮小後の段階PASS、拡大第1frameで本文clipあり・操作shapeなし。Aの最終続行／取消未到達）、COV-007-Bは8/8 PASS（短文、実操作・状態比較まで）。初期に加えサイズ拡大時にも固定操作領域欠落の再現を確認。
- テスト仕様§7.7.1へ結果反映。fmt 164637793039の2 hunkとClippy 164637793372の非推奨API `Context::style()` を `global_style()` へ置換する追加テスト側修正のみ反映。期待値・製品コード不変、修正後CI未確認。テスト失敗により後続integration・coverage report未実施。
- 次工程：利用者承認後に表示処理のみA案で修正し、全件Green・coverageを確認する。実機IT-01〜08、100% coverage、branch計測、Root異常通知、SAVE-RECOVERY残存検証は未完了。develop未マージ。

## Open判断画面A案の表示処理修正（2027-01-02）

- PR #8 HEAD `03d451c228c24773cc174a81c8a650077f0fc6bc` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53166762934) と [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53166762924) を照合。4 jobで先行RED同一（111 PASS / 2 FAIL、COV-006 4/8、COV-007-A 0/4、B 8/8、UT-01〜22、COV-001〜005 PASS）。fmt・Clippy PASS。テスト仕様§7.7.2へ記録。
- 利用者承認に基づき、表示設計§8.2.3に対応する製品修正を `src/lib.rs` のみに配置。共通操作描画を別IDの非表示・非操作子Uiで計測し、Window実利用可能領域・clip・Frame余白から操作必要高を優先確保して残余をScrollArea上限にする。短文は自動縮小、既存Window既定高さ・幅制限は維持。再描画要求を追加しない。
- 実クリック結果を既存の続行／取消経路へ渡す。判定ロジック、Controller、Adapter、Event、Dirty、終了、詳細状態、公開API、Localization、保存処理、追加含む全テストコードとCI設定は変更しない。ローカルRust toolchainなし、CI実行結果は次に確認する。
- Windows実機IT-01〜08未実施、100% coverage未達、branch未計測、Root異常通知、SAVE-RECOVERY残存検証、develop未マージを維持。

## Open判断画面A案実装後のGreen確認（2027-01-02）

- `66736c5ab5986662a30fde5d5b44d59613a6b539` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53169774212)・[Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53169774197) を照合。Windows/Linux/macOS/coverageの4環境で各407/407（library 113、その他294）PASS。UT-01〜22、COV-001〜005、COV-006 8/8、COV-007-A 4/4、B 8/8 PASS。先行REDのテストコード同一Blob SHAを確認。
- Clippy (164649042931) PASS。fmt (164649042651) はlib.rsの既存処理移動による2 hunkの整形差分のみFAIL、報告差分を適用。整形後CIは未確認。製品処理・テスト期待値変更なし。
- coverage artifact 18413233455のLLVM JSON：全体line 55.48%（6653/11991）、region 52.57%（5987/11388）、function 57.84%（697/1205）、lib.rs line 24.95%（803/3219）。新設操作描画・本文高さ算定のファイル集約未実行region-entryなし。branch/MC/DC未計測、全体100%未達。テスト仕様§7.7.3に実結果を反映した。
- 次工程：整形後CIを確認し、承認後Windows実機IT-01〜08へ進む。Root異常通知、SAVE-RECOVERY残存検証、全体カバレッジ100%は未完了。develop未マージ。

## Open判断画面の整形後CI合格・実機検証準備（2027-01-02）

- `2d2242a06846dbc198cf01dbbeb12184dea587bc` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53170400465) と [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53170400442) の4環境で各407/407（library 113、その他294）、OPEN-UI-UT-01〜22・COV-001〜007全PASS。fmt・ClippyもPASS。coverage report line 55.46%（6648/11986）、region 52.57%、function 57.84%、branch/MC/DC未計測。artifact 18412474876確認。全体100%未達。テスト仕様§7.7.4に記録。
- 利用者承認後、Windows実機IT-01開始前の準備をテスト仕様§5.1（OPEN-UI-IT-01-00）として具体化した。旧SR-UI-03-EXITのA/Bを保全し、OPEN-UI専用日時付きBackup配下にdetached source、target、5 Projectコピー、全ファイル比較基準・transcriptを用意する。製品基準は上記CI合格commitに固定する。既存verify_save_recoveryでまずR01〜R03を独立再現し、Application固有R04〜R06は後続の検証用Adapter対応が必要。
- 旧基準CSV、コピー前後の全ファイルSHA-256、ビルドとHEADを利用者出力で確認してから故障注入・GUI操作を始める。準備結果未取得、IT-01〜08未完了。製品コード・テストコード・公開APIに変更なし。Root異常通知、SAVE-RECOVERY残存検証、100% coverage、develop未マージを維持。

## Open判断画面Windows実機 IT-01準備・R01合格（2027-01-02）

- テスト仕様§7.8に利用者提供の準備ログおよび実機R01の画面・Event・ファイル比較を記録した。基準 `2d2242a06846dbc198cf01dbbeb12184dea587bc`、隔離root `D:\WORKPLACE\M1SH\DEV\Backups\workflow-ide-framework\OPEN-UI\IT01-20270102-021252597`、IT-01-00 PASS。旧baseline CSV 8ファイルもR01開始前に一致。
- R01（Framework設定欠落）PASS。日本語・暗色Themeでmetadata名Project-B、Root全文、固有理由、既定値使用、続行／取消、詳細なしを確認。判断待ちではA・saved-A・1/1を保持。取消後の通常終了でAのCloseRequestedを確認、OPEN_ATTEMPT/OPEN_SUCCESS/Openedは各1、SAVE/OPEN_FAILEDは各0、終了順序正常。ExitCode値は空欄で数値未確認。終了後の独立コピー19ファイル＋旧A/B 8ファイル一致。退避済み設定・注入後基準・EventログはR01証跡ディレクトリに保持。
- 次工程はIT-01-R02、続いてR03の独立検証。IT-01全体・IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、100% coverage未達を維持。今回の更新はドキュメントのみ、develop未マージ。

## Open判断画面Windows実機 IT-01-R02合格（2027-01-02）

- テスト仕様§7.8.1に利用者提供のR02 transcript・折りたたみ／展開画面を反映。基準HEAD・実行ファイル／lockのSHA-256、既存R01を含む事前比較一致。R02の設定だけを不正TOMLに変更し、元設定をProject外へ保全。元の設定SHA-256 `0735CC01DA6961B439D1DB610E130613BF7E0905EC308B56756A93F1CA142F24`、注入後 `80097F455164611667E523D478561808FA58F33AD0923B69C3CCDA6414A85ACD`。
- R02 PASS。日本語・暗色Themeで候補名・Root・固有理由・既定値使用・続行／取消、詳細の折りたたみ状態と展開状態で実解析エラー表示を確認。詳細Debug表現のエスケープ文字は現行設計どおりで可読性改善余地あり。再折りたたみ後の個別画像未取得。判断待ちと取消後はA・saved-A・1/1を維持。OPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED各0、終了順序正常、ExitCode 0、独立コピー19＋旧A/B 8の全27ファイル一致。
- 次工程はIT-01-R03。IT-01全体・IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、100% coverage未達を維持。ドキュメントのみ更新、develop未マージ。

## Open判断画面Windows実機 IT-01-R03再検証（2027-01-02）

- テスト仕様§7.8.2へ記録。初回R03は先行A Openの操作漏れのためA保持の検証には不採用。R03再実行時の既存ディレクトリ保護エラーは製品障害ではない。前回の注入結果・基準を保全し、追加注入なしでR03-R1を実行した。
- R03-R1（`R03-R1-20270102-091648449`）のログ・実画面でA/saved-A/1/1保持、候補B-R03のRoot・Save ID不一致・両ID（`save-1798470228740526000-4`／`save-1798470228740526000-999`）・既定値使用説明・操作ボタンを確認。OPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED各0、終了順序正常・ExitCode 0、開始前後27ファイル一致。初回の折りたたみ／展開画像と再試行の展開画像あり。再試行の展開後の再折りたたみ操作の結果は利用者確認待ち。
- R03の観測済み条件は合格。再折りたたみ確認後にIT-01全体の合否を確定する。その後はIT-02のApplication固有判断用Adapterの検証設計。製品コード変更なし。IT-02〜08、100% coverage未達、Root異常通知、SAVE-RECOVERY残存検証、develop未マージを維持。

## Open判断画面Windows実機 IT-01全件合格・IT-02検証用Adapter対応案（2027-01-02）

- 利用者の正常な再折りたたみ操作の明示確認を受け、テスト仕様§7.8.3でR03-R1をPASSと確定した。再折りたたみの追加画像は未取得、初回R03の操作漏れは不採用試行として保持。IT-01はR01/R02/R03の3/3 PASS。IT-01-00もPASS。
- 次工程のIT-02は既存 `examples/verify_save_recovery.rs` の公開Consumer APIを利用した実Adapterに任意の検証用TOMLプロフィールを追加するA案を推奨（テスト仕様§5.2、承認待ち）。ファイルなしは既存正常経路、異常fixtureは明示エラー。実payload検査・状態観測維持、候補の互換性／整合性返却値・理由・可否を独立制御してログ化する。旧製品コード・既存バイナリ・IT-01成果は不変。
- R04、R05、R06可／不可を理由あり／なしで8試行、R05＋R06同時拒否の理由4組合せを加え計12試行案。全件取消、拒否時は実操作でも続行不可確認。別worktree・別target・ケース別Project・process、注入後基準と実画面・Eventを採取予定。新規fixtureのテスト設計・コード配置・実装・ビルド・実機試行は未実施。利用者承認後に番号付きテスト設計から進める。
- IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、100% coverage未達は維持。今回はドキュメントのみ、develop未マージ。

## Open判断画面 IT-02 A案確定・検証用Adapter単体テスト設計（2027-01-02）

- 利用者のA案承認を受け、テスト仕様§5.2の既存検証example拡張案を採用、B案は不採用。製品・正式Project仕様・公開API・旧実機証跡を変更しない。基準PR #8 HEAD `f6c6eee8605c500dbebd4b63fc9f09643c3376e8`。
- §5.2.3にOPEN-UI-PROBE-UT-01〜14を設計。プロフィールなし／明示正常、Converted・Incompatible各6条件、Inconsistent 24条件、IT-02全12プロファイル、strict schema/読取エラー、既存payload検査、候補分離、状態・ファイル保全、既存Open/Saveの回帰を対象とする。
- 既存ProbeAdapterのpublic traitメソッドを直接呼び出すテストを先行配置する計画。未定義APIによるコンパイル失敗をREDと数えない。追加依存なし、独立短命fixture、明示exampleテスト実行・全OS CI・カバレッジを確認する。既存製品UT/COVは変更しない。全体coverage100%未達・分岐未計測維持。
- 今回はテスト設計とドキュメント更新のみ。利用者承認後テストコード配置→先行RED/既存回帰確認→example実装の順に進む。IT-01 3/3 PASS、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証は未完了、develop未マージ。

## Open判断画面 IT-02 検証用Adapter単体テスト先行配置（2027-01-02）

- 利用者承認に基づき、基準PR #8 HEAD `8c083e6002d9adaca686c81afcc694792b8948d2` のテスト仕様§5.2.3に対応するOPEN-UI-PROBE-UT-01〜14を `examples/verify_save_recovery/open_decision_probe_tests.rs` に配置。14番号、計133 subcase（実行・合格数ではない）。example本体にはテスト時だけのmodule宣言を追加。
- 実ProbeAdapterの既存公開traitを直接呼ぶ。全subcaseに識別番号・期待値不一致の集約、各inspect/check直後の状態/Status/ディレクトリ・全バイト比較、strictエラーと候補間の非キャッシュ性、既存Open/Save回帰を含む。実GUI、正式Project、製品処理、公開API、依存/CI設定、旧実機証跡、既存UT/COVには変更なし。
- 作業環境のRust toolchain未導入。正常36＋IT-02 12プロフィールのTOML構文を別解析器で確認したが、Rust実行/fmt/Clippy/RED/coverage未確認。テスト仕様§5.2.4へ配置を記録。次工程は実CIで先行REDと既存回帰を確認し、利用者承認後にexample Adapterを実装する。
- IT-01 3/3 PASS、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、100% coverage未達・branch未計測を維持。develop未マージ。

## Open判断画面 IT-02 検証用Adapter先行RED確認・整形（2027-01-02）

- `da3a5000d0d0ee1feee0f435deb89d0dfed2dd8b` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53244731373) と [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53244731387) のWindows/Linux/macOS/coverage全4ログを照合。各既存407/407 PASS（library 113、その他294）、追加PROBE-UTは5 PASS/9 RED、総421テスト。133 subcaseは24 PASS/109 RED、不合格IDの集合が全4ログで一致。03〜09、11/12が未実装profileの判定値/エラー期待不一致、01/02/10/13/14 PASS。fixture構築・状態/ファイル比較の失敗やコンパイルエラーなし。
- Clippy PASS、fmtは新規テストのみ23 hunk FAIL。実CIのrustfmt差分の全hunkを元ソースと照合し適用。テスト条件・期待値・番号、製品コード・example Adapter実装不変。テスト仕様§5.2.5へ記録。整形後再CI待ち、coverage report未生成。100%未達・分岐未計測維持。
- 次工程は整形後のRED再現確認と利用者承認後の検証用Adapter実装。IT-01 3/3 PASS、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、develop未マージを維持。

## Open判断画面 IT-02 先行RED再確認・検証用Adapter実装（2027-01-02）

- 基準HEAD `23b8cef024a6a842bf8d2aa7a09faef2ca86bb1d` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53245720550) と [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53245720518) を確認。fmt・Clippy PASS、Windows/Linux/macOS/coverage各既存407/407 PASS、PROBE-UT 5 PASS/9 RED、133条件24 PASS/109 RED。4ログでRED ID集合一致、前回と同じ番号・不合格内訳。fixture・状態/ファイル比較・コンパイル失敗なし。coverage report未生成。
- 利用者承認後、`examples/verify_save_recovery/open_decision_probe.rs` に任意の検証用TOMLプロフィール読取・厳密な型/属性検証・公開互換性/整合性enumのマッピングを実装。既存exampleのinspect/checkから既存payload検査の後に呼出す。両軸は都度検証し、case/reason原文・元io error kindと原因を維持する。プロフィールなしは従来経路。有効プロフィール時にINSPECT_PROFILE/CHECK_PROFILEでcase・候補Root・実返却値をログ化する。
- テスト仕様§5.2.6へ記録。製品コード、公開API、先行テスト、既存Open/Save処理、依存・CI・Localization・旧実機証跡は変更しない。実装後のRustコンパイル・fmt/Clippy・GREEN・coverageは未確認。次工程はCI確認とカバレッジ不足の特定。IT-01 3/3 PASS、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、全体100%未達・branch未計測、develop未マージ。

## Open判断画面 IT-02 検証用Adapter実装後GREEN・coverage確認（2027-01-02）

- `b3eb193873358ff95dd1116b35a207d742f4c0ab` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53248465664) と [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53248465653) の全job成功を確認。Windows/Linux/macOS/coverageの実ログ各421/421 PASS、既存407、PROBE-UT-01〜14全件。133 subcaseは各番号の集約assert合格によりPASS（成功時の個別ログは省略）。失敗・ignored 0、fmt・Clippy PASS。
- 既存reportはRegions 52.57%（5987/11388）、Functions 57.84%（697/1205）、Lines 55.46%（6648/11986）、Branches 0/0未計測。JSON artifact 18445995739 upload成功。exampleのテストは実行されているがreport対象からexamplesが除外されている。cargo-llvm-cov v0.9.4の既定除外と `--include-examples` を公式READMEで確認。追加実装のcoverageは未計測であり100%合格とは扱わない。
- テスト仕様§5.2.7に記録、次工程は既存reportを維持したCIのexample追加report（A案・推奨）またはWindows隔離計測（B案）の承認。Branchの計測可否・不足テストは別工程。今回ドキュメントのみ変更。IT-01 3/3 PASS、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、全体100%未達、develop未マージ。

## Open判断画面 IT-02 A案確定・example coverage追加report（2027-01-02）

- §5.2.7のA案を利用者承認、基準HEAD `3881b21d8ac9117834fd0a7021e04a555dce53ca`。一時的なPR検証用 `.github/workflows/open-commit-coverage.yml` の従来計測・report・JSON uploadをそのまま維持し、同じ計測データに `--include-examples` を指定した別reportを追加。missing lines付きテキストとJSONを独立artifact `open-commit-coverage-with-examples` に保存する。既存reportのファイル名・artifact名は変更しない。
- テスト仕様§5.2.8へOPEN-UI-PROBE-COV-01〜03の確認条件を記録。対象新規moduleの関数・行・regionの分母と未実行箇所を既存example全体・従来製品reportと分離して評価する。branch/MC/DC未計測、全体100%未達を維持。
- 今回の変更はworkflowおよびドキュメントのみ。新HEADのCI結果は未確認、既存テスト・製品・example・Step 1 workflow・旧実機証跡は変更なし。IT-01 3/3 PASS、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、develop未マージ。

## Open判断画面 IT-02 example追加coverage結果（2027-01-02）

- 対象HEAD `dd2864083565d7c0b04d07e179415928827af893` の [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53250258713)・[Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53250258715) 全job PASS。Windows/Linux/macOS/coverage実ログ各421/421（407既存＋PROBE-UT-01〜14、失敗・ignored 0）、fmt・Clippy PASS。
- 従来および追加report生成、artifact 18446287172・18446925538 upload成功。追加reportの実ログから `open_decision_probe.rs` Regions 130/130、Functions 11/11、Lines 91/91（各100%・未実行0）を確認。既存example本体はRegions 29.30%、Functions 33.33%、Lines 33.71%。今回の委譲行122/132は未実行一覧にない。従来report合計の数値は前回と一致（52.57%/57.84%/55.46%）。branch 0/0、MC/DCは未計測であり全体100%未達を維持する。
- テスト仕様§5.2.9へOPEN-UI-PROBE-COV-01/02 PASS、03のregion/function/line合格・branch未計測を記録。次工程案はstable計測を維持した別nightly jobによるbranch計測（承認待ち）。既存製品、example、テスト、CI設定には変更なし。IT-01 3/3 PASS、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、develop未マージ。

## Open判断画面 IT-02 分岐計測方針承認・nightly隔離CI（2027-01-02）

- §5.2.9の分岐計測案を利用者承認。基準HEAD `ccbb99d2fc380768cfb2754d7705d622bf7e980e`。既存temporary workflowのstable `coverage` job・従来2 artifactは不変。同workflowへ独立runnerの `probe_branch_coverage` jobを追加し、対象PR head SHA（手動実行ではgithub.sha）を明示checkout、nightly＋llvm-tools-preview、cargo-llvm-cov 0.9.4、各実version/HEAD/Cargo.lock SHA-256記録、`--example verify_save_recovery --all-features --locked --branch --no-report -- --nocapture` による14番号の明示計測を行う。
- `--branch --include-examples` でsummary・JSON・branch実行回数付きdetail textを生成し、toolchain情報を含む独立artifact `open-decision-probe-branch-coverage` に保存する。テスト仕様§5.2.10にOPEN-UI-PROBE-COV-04〜06の確認条件を記録。
- 追加jobの実測はCI待ち。nightlyは初回実versionを記録し、0/0を分岐合格扱いしない。MC/DCは未計測、既存stableの追加module3指標100%達成・全体100%未達を維持。製品、example、既存テスト、依存・公開API、旧実機証跡は変更なし。IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、develop未マージ。

## Open判断画面 IT-02 nightly初回CI環境エラー（2027-01-02）

- 対象HEAD `3c30b9c3ad445efb4122a734be024ea56f8fe709` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53251399971) 全job PASS、[Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53251400025) はstable job PASS・独立nightly job FAIL。実ログ4環境各421/421、PROBE-UT 14/14、失敗・ignored 0、fmt/Clippy PASS。追加moduleのRegions/Functions/Linesは130/130、11/11、91/91各100%、従来reportも前回同値。
- nightly job 164909297592は対象HEAD checkout、nightly導入（channel更新日2027-01-02、rustc 1.103.0-nightly commit `8fa4b7bfca30a67e44bb3fd5bb0ce33099975313`、LLVM 23.1.8）、cargo-llvm-cov 0.9.4導入まで成功。環境記録の `sha256sum Cargo.lock` で不存在エラー。その後の計測・テスト・report/branch artifactは未実施。.gitignoreのlock非追跡方針を設計時に見落としたことによる環境準備の失敗。
- テスト仕様§5.2.11へPROBE-COV-04環境FAIL、05未実施、06未判定を記録。次工程案はlock非追跡方針を維持し、隔離job内で先に生成・SHA/実lock保全、nightly-2027-01-02で再照合の上 `--locked` 計測（承認待ち）。今回はドキュメントのみ、CI設定・製品・example・テスト・依存は未変更。IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、全体100%未達・branch/MC/DC未計測、develop未マージ。

## Open判断画面 IT-02 Cargo.lock先行生成承認・nightly再検証準備（2027-01-02）

- §5.2.11の再検証案を利用者承認。基準HEAD `de5ea0f0f97d801ac4464feeac8032f28e646baa`。隔離nightly jobで `nightly-2027-01-02` を明示指定し、初回compiler commit/LLVMの一致を確認。cargo-llvm-cov 0.9.4および既存stable計測は維持。
- `cargo generate-lockfile` をhash取得前に実行、Cargo.lock非空・SHA-256・toolchain情報を計測前の独立artifact `open-decision-probe-branch-environment` に保全。`--locked` 計測後にhash一致を確認、最終branch report artifactにもlock/checksumを同梱。lock非追跡方針・製品依存定義は変更しない。
- テスト仕様§5.2.12にPROBE-COV-04〜06-R1の再検証条件を記録。nightly実動作は新HEADのCI待ち。既存stableの追加module3指標100%達成・全体100%未達、branch/MC/DC未計測、IT-02〜08・Root異常通知・SAVE-RECOVERY残存検証未完了、develop未マージ。製品・example・既存テスト変更なし。

## Open判断画面 IT-02 nightly分岐再検証合格（2027-01-02）

- 対象HEAD `4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e` の [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53257787733)・[Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53257787758) 全job PASS。stable4実行ログ各421/421、PROBE-UT 14/14、失敗・ignored 0、fmt/Clippy PASS。nightly job 164929554613は14/14、nocaptureの133個subcase ID重複なし・全PASS。
- nightly-2027-01-02/rustc 1.103.0-nightly commit 8fa4b7bfca30a67e44bb3fd5bb0ce33099975313、LLVM 23.1.8、cargo-llvm-cov 0.9.4。Cargo.lock SHA-256 `86a88062be62fc0008138f78a8abe54c7f64054f9d97374fcb4c7bfd23ab9089`、計測後hash一致。環境artifact 18449686650、branch artifact 18448943246生成・upload成功。
- 追加module Regions 130/130、Functions 11/11、Lines 91/91、Branches 10/10（全4指標100%）。既存example本体はBranch 6/6だがLine 33.71%、Function 33.33%、Region 29.30%。製品全体のstable reportは従来同値、100%未達・MC/DC未計測を維持。テスト仕様§5.2.13へPROBE-COV-04〜06-R1 PASSを記録。
- 次工程は利用者承認後、IT-02 Windows実機12試行の独立検証環境準備。IT-01 3/3 PASS、IT-02〜08・Root異常通知・SAVE-RECOVERY残存検証未完了。今回はドキュメントのみ、製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02 Windows実機準備開始（2027-01-02）

- 利用者承認、テスト仕様§5.2.14へOPEN-UI-IT-02-00-A（旧基準・保全確認）、B（独立source/target/appdataとビルド）、C（12ケースの独立fixture）の準備順序を記録。PR #8 HEAD `7cd9c4fa2ffa594f9f604f336d23826850b62bc2` はCI合格 `4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e` から文書のみ差分。実機ビルド対象はCI合格commitに固定する。
- 最初のAでは旧SR-UI-03-EXITのA/Bとbaseline-A/B.csv、IT-01の正常A/B、全projects 19ファイル、旧HEAD/実行ファイル/Cargo.lockを読取照合し、日時付き新規IT02 rootへmanifestとtranscriptを保全。旧証跡・元Projectは変更しない。欠落・差異・実行中・衝突で中断。Aの利用者ログ確認後B、Cへ移行する。
- 今回は文書・実施手順のみ。実機準備・12試行未実施、IT-01 3/3 PASS維持、Adapterの計測4指標100%合格・全体100%未達/MC/DC未計測。製品・example・テスト・CI設定変更なし、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、develop未マージ。

## Open判断画面 IT-02-00-A合格・B独立ビルド準備（2027-01-02）

- 利用者提示の preparation-A.log に基づきAをPASS。検証root D:\WORKPLACE\M1SH\DEV\Backups\workflow-ide-framework\OPEN-UI\IT02-20270102-155635366。製品・検証example基準4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、PR #8 HEAD 02bea62780ac5217aa866991dc44a81f34d3873a（基準から文書2件のみ）。Git 2.51.0.windows.1、rustc/cargo 1.95.0、Windows MSVC、LLVM 22.1.2。
- IT-01のHEAD・exe/lock SHA-256、旧A/B各4ファイルとIT-01の正常A/Bコピーの一致、IT-01全projects 19ファイルの現況inventoryを確認。テスト仕様§5.2.15に結果・証跡・後続比較基準を記録。
- 次のBは固定commitの独立detached worktree、別target/appdata、新規lock生成後のlocked build、成果物hashと旧証跡再照合。Gitの共有object store/worktree管理情報を除き旧source/target/lock/Projectへ書き込まない。GUI起動・profile注入・CはB合格確認まで実施しない。
- 今回は文書更新とB手順提示のみ。IT-01 3/3 PASS、IT-02のB/Cと12試行、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02-00-B合格・C独立fixture準備（2027-01-02）

- 利用者提示の preparation-B.log を確認、B-01〜06 PASS。検証rootはIT02-20270102-155635366、固定detached HEAD 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、rustc/cargo 1.95.0（Windows MSVC、LLVM 22.1.2）。新規lock生成・locked example build成功（1m26s）、作業ツリーclean。
- 新Cargo.lock 121691 byte、SHA-256 C7B163D3FA30928CA96A2D45104A1A5691E25B9A9AC6B357549C8A9D915BE549（ビルド前後一致）。新exe 48855040 byte、SHA-256 63309D0D1174E8FF8C60F30EE893A0BF00059C747CD74D73A325AC99995F5888。旧A/B 8＋IT-01 projects 19ファイルおよび旧HEAD/lock/exeを前後照合し一致。
- テスト仕様§5.2.16へ結果とC-01〜05手順を記録。元正常A/BとB-R01〜12の独立コピー（14件、56ファイル）を新rootで作成し、固定commit UT-06と一致する12プロフィールのみ追加（68ファイル）。注入前後のmanifest、case/profile hash、旧証跡・新ビルド比較、transcriptを保全する。プロフィール12件のTOML構文を別解析器で確認。CのWindows実行は利用者ログ待ち。
- A/B PASS、C・IT-02全12実機試行は未完了。GUI起動・Open/SaveはCでは行わない。IT-01 3/3 PASS、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02-00-C合格・R01実機試行準備（2027-01-02）

- 利用者提示の preparation-C.log に基づきC-01〜05 PASS。固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、検証root IT02-20270102-155635366。A/B/C準備3/3 PASS。
- 独立14Project、注入前56ファイルと正常元の照合PASS。12プロフィールの全hash照合と実ログ内容を§5.2.2/PROBE-UT-06に照合し、全12条件一致。注入後68ファイル（元56不変＋追加12）一致。注入前後のmanifest・profile manifestを保全。旧27ファイル・旧/新ビルド・新build manifest再照合PASS。
- テスト仕様§5.2.17へ記録。次工程はR01（Converted/Consistent、互換性reasonあり）。独立processでA通常Open→B-R01候補判断・画面確認→キャンセル→A状態維持確認→通常終了。続行はIT-06まで行わない。実Adapterの両PROFILEログ、Event順序/回数、前後の全ファイル比較、画面証跡を取得する。実機操作・画面未確認をPASSにしない。
- 今回は文書更新・R01手順提示のみ。IT-01 3/3 PASS、IT-02実機0/12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02-R01初回実機結果・ExitCode再取得（2027-01-02）

- 利用者提示のR01/verification.log、スクリーンショット3枚を確認。固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、IT02-20270102-155635366。Converted/Consistent、原文reason、候補名・Root、続行/キャンセル、不必要な説明/詳細なし、Aの状態・Registry・Panel保持を確認。両PROFILE各1、OPEN_ATTEMPT/OPEN_SUCCESS/Opened各1（Aのみ）、SAVE/OPEN_FAILED 0、終了Event順序一致。新旧計95ファイル、両ビルド前後SHA-256・HEAD一致。
- 初回ExitCodeは空欄、検証スクリプト末尾の0比較で自動検証停止。表示・状態・Event・保全条件はPASSだが実際の終了コードは未観測、R01全体保留（IT-02 0/12）。製品エラーとは断定しない。テスト仕様§5.2.18を記録。
- 次は初回証跡を保持し別日時root R01-R1で再試行。ProcessStartInfo/System.Diagnostics.Process直接起動・handle保持・非同期stdout/stderrコピー・WaitForExit後のExitCode取得。事前にcmdの0/7で同一取得手順を確認し、失敗時GUI起動なし。同じfixture/ビルド、画面、Event、全95ファイル、終了コード0の確認後R02へ進む。再試行は未実施。
- 今回文書更新のみ。IT-01 3/3 PASS、IT-02 R01保留、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02-R01-R1-A終了コード捕捉の自己検証（2027-01-02）

- R01-R1-20270102-165842329の実ログではcmdのExitCode 0/7取得に成功したが、呼出側比較で停止。GUI未起動・Project操作なし。R01初回の表示/Event/保全条件合格を維持、実Application ExitCode未観測のため実機0/12（R01保留）。
- 原因候補はPowerShell関数success streamへのTask.GetAwaiter().GetResult()結果混入（2呼出の出力未抑制）。件数・型の実証がないため未確定。テスト仕様§5.2.19へ記録。次はR01-R2-Aのみ、未抑制時の戻り値診断、[void]抑制後の0/7それぞれInt32単一値・stdout/stderr内容照合。別日時rootへ証跡保存。合格確認後にGUI再試行。
- 今回文書更新のみ。製品・example・テスト・CI設定変更なし、develop未マージ。IT-01 3/3、IT-02以降、Root異常通知、SAVE-RECOVERY残存検証、全体coverage100%未達・MC/DC未計測の状況は不変。

## Open判断画面 IT-02-R01-R2-A自己検証合格（2027-01-02）

- R01-R2-A-20270102-180557021のログで原因確定。PowerShell 5.1.26100.10248、未抑制は0/7ともにVoidTaskResult×2＋Int32×1の3件。両Task結果を[void]で抑制後は各Int32単独（0/7）、stdout/stderr内容一致、自己検証PASS。
- テスト仕様§5.2.20へ記録。次のR01-R2-Bは合格済み自己検証・固定HEAD/ビルド/既存fixtureを使い、別日時root・子process専用AppDataでGUI再実施。実ExitCode 0/単一Int32、画面、両PROFILE、Event、全95ファイルの前後照合を確認。初回・R1・R2-A証跡保全。実機R01合格確認後にR02へ移行。
- 今回は自己検証のみ合格、実機R01保留（IT-02 0/12）、IT-01 3/3 PASS、残課題・coverage状況不変。製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02-R01最終合格・R02試行準備（2027-01-02）

- R01-R2-B-20270102-194832892ログおよび画面2枚を照合、01〜07全条件合格。戻り値1件・System.Int32・実ExitCode 0。候補Converted/Consistent（互換性reasonあり）両PROFILE各1、AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、終了Lifecycle順序PASS。画面の候補名・Root・理由・操作・取消後Aの状態/Registry/Panel保持一致。旧27＋新68ファイル、両ビルド及びR01 profile前後一致。初回および自己検証各証跡保全。
- テスト仕様§5.2.21へ記録。R01最終PASS、IT-02 1/12。次はR02（Converted reason=None、Consistent、続行可）。定型理由のみ・不要表示なし・A保持・取消の確認。固定ビルド/準備済みR02 profile、実証済み終了コード取得手順を使用し別証跡rootに実機結果を保全。
- 今回文書更新のみ。IT-01 3/3 PASS、IT-02 R02〜12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02-R02合格・R03続行不可試行準備（2027-01-02）

- R02-20270102-195848951ログ・画面2枚を照合、R02-A〜H PASS。戻り値単一Int32、ExitCode 0、Converted reason=None/Consistent、両PROFILE各1、AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、Lifecycle順序PASS。定型理由のみ・候補名/Root・続行/取消・不要表示なし、A状態/Registry/Panel保持、旧27＋新68ファイルと両ビルド・R02 profile前後一致。R02最終PASS、IT-02 2/12。
- テスト仕様§5.2.22へ記録。次はR03（Incompatible、互換性reasonあり、Consistent、続行不可）。不可説明・無効ボタンを実操作しても候補未確定・判断画面/A保持、取消後状態・実Event・全95ファイル照合を確認する。検証済み終了コード取得方式、固定ビルド/既存R03 profileを使用し証跡分離。利用者の実操作確認も要する。
- 今回文書更新のみ。IT-01 3/3 PASS、IT-02 2/12、R03〜12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02-R03合格・R04続行不可試行準備（2027-01-02）

- R03-20270102-202706605ログ・画面2枚と利用者の無効続行クリック無反応/A維持報告を照合、R03-A〜H PASS。単一Int32、ExitCode 0、Incompatible reasonあり/Consistent、両PROFILE各1、AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、Lifecycle順序PASS。候補名/Root・理由・不可説明・無効続行/取消・不要表示なし、取消後A状態/Registry/Panel保持。旧27＋新68ファイル、両ビルド・R03 profile前後一致。R03最終PASS、IT-02 3/12。
- テスト仕様§5.2.23へ記録。次のR04はIncompatible reason=None/Consistent、続行不可。追加reasonなし、不可説明・無効ボタン実クリック無反応・A維持、取消後状態、実Event・終了コード・全95ファイル照合を採取。固定ビルド/既存R04 profile、検証済みProcess捕捉を使用、証跡分離。
- 今回文書更新のみ。IT-01 3/3 PASS、IT-02 3/12、R04〜12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02-R04合格・R05不整合続行可試行準備（2027-01-02）

- R04-20270102-224337330ログ・画面2枚を照合、R04-A〜I PASS。単一Int32、ExitCode 0、Incompatible reason=None/Consistent、両PROFILE各1、AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、Lifecycle順序PASS。候補名/Root・定型理由・不可説明・無効続行/取消・不要表示なし、R04-I手動クリック結果Y、取消後A状態/Registry/Panel保持。旧27＋新68ファイル、両ビルド・R04 profile前後一致。R04最終PASS、IT-02 4/12。
- テスト仕様§5.2.24へ記録。次のR05はCompatible／Inconsistent reasonあり、can_open=true、can_recover=true、handled=false。定型不整合理由と原文reason、続行有効・取消有効、不可説明・既定値説明・復旧操作等なしを確認。続行せず取消、A維持、実Event・終了コード・全95ファイル照合を採取。固定ビルド/既存R05 profile、検証済みProcess捕捉を使用、証跡分離。
- 今回文書更新のみ。IT-01 3/3 PASS、IT-02 4/12、R05〜12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02-R05合格・R06不整合続行可（理由なし）試行準備（2027-01-02）

- R05-20270102-234029175ログ・画面2枚を照合、R05-A〜H PASS。単一Int32、ExitCode 0、Compatible／Inconsistent reasonあり（can_open=true、can_recover=true、handled=false）、両PROFILE各1、AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、Lifecycle順序PASS。候補名/Root・定型理由/原文reason・続行有効/取消・不要表示なし、取消後A状態/Registry/Panel保持。旧27＋新68ファイル、両ビルド・R05 profile前後一致。R05最終PASS、IT-02 5/12。
- テスト仕様§5.2.25へ記録。次のR06はCompatible／Inconsistent reason=None、can_open=true、can_recover=true、handled=false。定型不整合理由のみ、続行有効・取消有効、不可説明・既定値説明・復旧操作等なしを確認。続行せず取消、A維持、実Event・終了コード・全95ファイル照合を採取。固定ビルド/既存R06 profile、検証済みProcess捕捉を使用、証跡分離。
- 今回文書更新のみ。IT-01 3/3 PASS、IT-02 5/12、R06〜12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## Open判断画面 IT-02-R06合格・R07不整合続行不可試行準備（2027-01-02）

- R06-20270102-235112415ログ・画面2枚を照合、R06-A〜H PASS。単一Int32、ExitCode 0、Compatible／Inconsistent reason=None（can_open=true、can_recover=true、handled=false）、両PROFILE各1、AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、Lifecycle順序PASS。候補名/Root・定型理由のみ・続行有効/取消・不要表示なし、取消後A状態/Registry/Panel保持。旧27＋新68ファイル、両ビルド・R06 profile前後一致。R06最終PASS、IT-02 6/12。
- テスト仕様§5.2.26へ記録。次のR07はCompatible／Inconsistent reasonあり、can_open=false、can_recover=true、handled=false。定型不整合理由/原文reason、不可説明、続行無効/取消有効、既定値説明・復旧操作等なしを確認。無効続行の実クリックで無反応・A維持、取消後A維持、手動結果・実Event・終了コード・全95ファイル照合を採取。固定ビルド/既存R07 profile、検証済みProcess捕捉を使用、証跡分離。
- 今回文書更新のみ。IT-01 3/3 PASS、IT-02 6/12、R07〜12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## 未確認事項

- 現行developのResource Registry実体、状態型、Panel構造と設計内容の対応。
- SAVE-RECOVERY仕様の生成前に必要なHLDocS入力、生成条件の最終確認。
- 上記決定事項の既存仕様との重複・矛盾の確認。

## 次工程

1. developの最新仕様・実装関連ファイルを取得し、既存仕様との差分を確認する。
2. 第5章ResourceのSAVE-RECOVERY中心仕様を作成する。（完了）
3. 第2章・第4章の関連仕様を作成する。（完了）
4. 番号付きテスト仕様を作成する。（配置完了・規約検証前）
5. HLDocS構造・参照・Traceabilityを検証する。

---

目次 > LLM_WORKSPACE > worklog > SAVE-RECOVERY Resource復旧設計 WorkLog

<!--
HLDocS:LLM-MANAGED
doc_id: doc-20261126-000000Z-4E7B
lang: ja-JP
canonical_title: SAVE-RECOVERY 結合テスト仕様
document_type: testspec
canonical_document: true
transport: [true_out]
-->

[目次](../目次.md) > テスト仕様 > SAVE-RECOVERY 結合テスト仕様

# SAVE-RECOVERY 結合テスト仕様

実際の領域間連携を検証する。ファイル操作は隔離した一時ディレクトリで行い、競合条件は制御可能な検証器と同期点で再現する。各列挙条件は独立に検証し、実描画の確認結果は別途記録する。

## SAVE-RECOVERY-IT-SPEC-001 監視異常と状態保持
<!-- hldocs:sec_id=sec_60721e4ee3df6e9d6685745e -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_e157eb7f35e664379a4b9553 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_36d084a1dc4de0b1503d1a38 -->

### 前提条件

編集中のProjectを監視する。

### 検証内容

通常のResource変更とRootの消失・アクセス不能を個別に発生させる。Root回復後、既存Openによる同一Rootの開き直しの成功・失敗・取消を評価する。未保存のApplication編集とFramework編集がある状態で共通Dirty確認の承認・取消、Applicationの互換性／整合性検査中と判断待ち、承認後のOpen失敗およびOpen成功を個別に評価する。実際に異なる保存済みデータと未保存編集を保持するApplication Adapterを使用し、確定APIの成功／失敗、利用者判断後と即時Open、通常保存と保存世代方式を個別に評価する。

### 期待結果

Root異常を通常変更と区別し、Projectと編集状態を保持する。通常Openと同じDirty確認および非破壊検査を適用し、承認のみでは未保存変更・Dirtyを消去しない。Open成立まで旧Projectを保持する。失敗・取消時は旧Framework・Application編集状態、Dirty、Registryおよびsessionを維持し、Openedを通知しない。成功時は新規セッションのRegistry・Watcher・検証状態を構築し、新セッションで変更通知を受けられる。旧検証結果は引き継がない。AdapterはOpen確定時にのみ1回呼び出され、失敗時は旧Application状態と旧Watcherを破棄せず、成功通知時には新Application状態と新Framework sessionを参照できる。保存済みデータはOpenによって変化しない。

### 実機結合テスト手順（実装後）

以下の枝番は既存の部品テストを再実行するだけでは確認できない、実際のKairi hostとApplicationの連携を対象とする。専用復旧機構や検証用Public APIは追加しない。状態を持つテストApplicationを用い、既存Event callback・デバッガ等で観測する。各試行で初期状態を復元し、旧／新のRoot、metadata、3 owner Dirty、Registry ID、編集中の値、保存ファイルの内容、Watcherの有無・同一性およびEvent列を記録する。

| 枝番 | 操作 | 合格条件 |
|---|---|---|
| 001-01 | Rootが利用可能な状態でResourceを作成・削除する。別試行でRootを隔離先へ移動して消失させる。別試行でOS権限を変更して読み取り不能にする（テストプロセス自身のread_dir失敗を事前確認）。 | 通常変更と、消失／アクセス不能通知が区別される。Root異常だけでCloseせず旧状態を維持。OSでアクセス不能を再現できない場合は未実施と記録する。 |
| 001-02 | Root復帰後、同一Root／別Rootをそれぞれ通常Openで選択し、Dirty確認で取消。別試行でDirty確認を承認してOpen判断待ちまで進め、その判断を取消。 | いずれも旧編集・Registry・Dirty・セッション・旧Watcherを保持し、確定APIを呼ばずOpenedなし。 |
| 001-03 | Dirty確認承認後にApplicationの確定処理を失敗させる。別試行でFramework候補構築を失敗させる。 | Application／Frameworkの旧状態を保持。旧Watcherを切替理由で破棄せず、Openedなし。Framework候補失敗時は確定API呼出なし。 |
| 001-04 | 通常保存と保存世代方式で、同一Rootの開き直しを即時Open／判断後Openのそれぞれで成立させる。 | 確定APIは1回。Openedも1回で通知時に新Application状態・新Framework状態が成立。旧WatcherはOpen成功時に破棄、新規Watcher・Registry・検証状態が構築される。保存済み内容不変。 |
| 001-05 | 開き直し成立後、新しいWatcherの対象Resourceに変更を発生させる。別Root切替の試行では旧Rootにも変更を加える。 | 新セッションの通知と表示更新が成立。旧Watcherの通知・旧検証結果が新セッションの結果として反映されない。 |
| 001-06 | Dirty状態でClose／Application終了を要求し、取消と破棄承認を個別に操作する。 | 取消時に旧状態を維持しClosed／Closingなし。承認後に既存Close／終了契約が成立する。Open用確定APIを呼び出さない。 |

### Windows実機検証（既存サンプルでの先行確認）

IT-SPEC-001/001-02・001-04のうち、Root正常時の同一Root Openに対するFramework metadataの利用者操作と通常保存ファイルの不変性を先行確認する。既存の `cargo run --example sample_minimum_application` を使用する。実機専用の製品機能・公開APIは追加しない。実行対象commitを記録し、既存作業ツリーとは別の検証用worktreeを使用する。Windowsの検証データ・記録は共通バックアップルート配下の `workflow-ide-framework/SR-UI-01` に置き、Windows Tempは使用しない。

| 検証番号 | 操作 | 期待結果 |
|---|---|---|
| SR-UI-01-01 | 新規Project-Aを作成し、説明を `saved-01` として保存。通常保存の `project.toml` と `framework/framework_settings.toml` のSHA-256を記録する。プロパティで説明を `dirty-01` に変更してOK。保存しない。 | 保存済み状態でタイトル末尾の `*` なし、編集後は `*` あり。 |
| SR-UI-01-02 | ファイルメニューの「プロジェクトを開く」で現在のRootを選び、未保存の変更の確認でキャンセルする。プロパティを表示し、変更せず閉じる。 | 現在のProject・説明 `dirty-01` ・タイトル末尾の `*` を維持。保存ファイルSHA-256不変。 |
| SR-UI-01-03 | 同一RootのOpenを再要求し、「保存せずに続行」を選ぶ。プロパティを表示し、変更せず閉じる。 | 説明が `saved-01` に戻る。タイトル末尾の `*` が消える。保存ファイルSHA-256不変。 |

この先行確認は既存サンプルのmetadata Dirtyのみを用いるため、Root消失・アクセス不能、Application編集、Framework設定編集、Registry・Watcher・Opened／確定回数、判断待ち、保存世代の検証を含まない。SR-UI-01全件合格でも001-02・001-04全体の合格とはしない。未実施の条件は既存の実機結合テスト手順に残す。

### 状態保持・監視対応Applicationによる実機検証（SR-UI-03）

既存exampleとは分離した検証用example `verify_save_recovery`（`examples/verify_save_recovery.rs`）を使用する。通常保存による検証を先行し、IT-SPEC-001/001-01〜06の該当部分を具体化する。製品API、独自Watcher、自動復旧、独自Root異常通知、自動再登録は追加しない。既存Adapter、Command、Menu、Status、ProjectEvent、ApplicationEvent、Project Panel ProviderおよびRegistryAccessだけで操作・観測する。

準備：共通バックアップルート配下の `workflow-ide-framework/SR-UI-03` に独立した検証worktree、Project-A／Project-B、ログと比較記録を置く。両Projectに `application/payload.txt`（A: saved-A、B: saved-B）、`resources/registered.txt` を用意する。明示操作で各Resourceを登録して保存し、各Projectの実際のRegistry IDと参照、metadata、payload、全保存対象ファイルのSHA-256を基準として記録する。Aの未保存値はdirty-A、metadataの未保存値はdirty-meta-Aとする。試行ごとに初期状態へ戻し、試行ID、操作、Adapter確定呼出回数の差分、Project/Application Event列、観測された値、ファイル比較結果を記録する。意図的な外部変更ファイル以外の保存対象を変更しない。

| 検証番号 | 対応枝番 | 操作 | 合格条件 |
|---|---|---|---|
| SR-UI-03-01 | 001-01 | Aを開き、resources配下に未登録の一時検証ファイルを外部から作成し、その後削除する。 | Hostの既存WatcherによりPanelが更新される。通常変更をRoot異常と扱わず、既存登録ID・編集値・保存内容を保持。 |
| SR-UI-03-02 | 001-01 | AをDirtyにしてRootを同じ検証親ディレクトリ内で隔離・復元。別試行でRootの読み取り不能を再現し復元する。 | OSからRoot正常、消失、アクセス不能を独立に確認する。Framework自身の観測結果で通常変更とRoot異常および消失／アクセス不能を区別し、旧Project・payload・metadata・Dirty・Registryを保持、Closed／Openedなし。Root状態を再現できなければ未実施、分類・通知が出なければFAIL。 |
| SR-UI-03-03 | 001-02 | AをDirtyにし、Root復元後にAをOpenしてDirty確認をキャンセル。初期状態を戻し、Bでも同じ取消を試行。 | Aのdirty-A、dirty-meta-A、Dirty、Registry、sessionを維持。確定呼出増分0、Openedなし。保存内容不変。 |
| SR-UI-03-04 | 001-03 | AをDirtyにし、確定失敗注入をONにしてA、別試行でBをOpenし、破棄を承認。 | 確定呼出増分1・エラー、旧Aのpayload・metadata・Dirty・Registry・session保持、Openedなし。保存内容不変。失敗注入は状態置換前に行う。 |
| SR-UI-03-05 | 001-04 | 失敗注入をOFFにしてDirtyなAを同一Root Open、破棄承認。 | 確定呼出増分1、Opened増分1。通知時のpayload=saved-A、通常保存のmetadata・登録ID/参照に復帰、Dirtyなし。保存内容不変。自動再登録なし。 |
| SR-UI-03-06 | 001-04/05 | A→BのOpen成立後、AおよびBのresourcesに別々の一時検証ファイルを外部から作成・削除。同一Root再Open後のAでも変更通知を検証する。 | Bのpayload=saved-B、Bの登録内容・Root、Opened増分1。新Rootの変更がPanelに反映され、旧Rootの内容・通知・検証結果が新セッションへ混入しない。保存内容不変。 |
| SR-UI-03-07 | 001-06 | AをDirtyにしてClose取消、別試行でClose承認。Aを再度開いてDirtyにし、終了取消と終了承認を個別試行。 | 取消時は旧状態を維持しClosed／Closingなし。承認時のみ既存Close／終了契約成立。Close／終了の確定Open呼出増分0。 |

SR-UI-03-07の再検証（OS終了要求の共通化）。通常保存のAを使用し、各試行開始前に保存基準を確認する。終了する試行は新しい実行ログを用いて起動し直し、各試行のOpenカウンタは絶対値ではなく開始時からの差分で判定する。修正前のSR-UI-03ログと比較基準を上書きしない。

| 検証番号 | 操作 | 合格条件 |
|---|---|---|
| SR-UI-03-07-A/B | 既存Close取消／承認を個別に再試験 | 取消時は旧Project/編集/Dirty/Registry維持、Closedなし。承認時のみClosed 1回、Panel/Registryの旧内容解除、Applicationは起動継続。 |
| SR-UI-03-07-C | AをDirtyにしてタイトルの*を確認し、rootウィンドウの×で終了を要求。確認待ちにもう一度×、次いで取消。再度×を押し再確認、取消。 | 初回から確認画面が表示され起動継続。重複要求でApplication CloseRequested増分0。取消時は旧A/dirty-A/dirty-meta-A/Dirty/Registry維持、Closed/Closingなし。再要求は新規としてCloseRequested 1回、再確認可能。 |
| SR-UI-03-07-D | DirtyなAの×終了要求に破棄承認。 | Application CloseRequested 1回、Project Closed 1回、その後Application Closing 1回、実プロセス終了。追加の確認やEventなし。 |
| SR-UI-03-07-E | ファイルメニュー終了とAlt+F4を別試行で要求。各経路のDirty取消および破棄承認を個別評価。 | C/Dと同じ終了契約。OS要求とキーボード処理の重複による追加Eventや再確認なし。 |
| SR-UI-03-07-F | CleanなAで×、Projectなしで×を別試行。 | 未保存確認なしで終了。Application CloseRequested/Closing各1回。Projectがある場合のみ、Closingより前にClosed 1回。 |
| SR-UI-03-07-G | AのOpen/Close Dirty確認待ちまたはOpen判断待ちで×（各条件を別試行、判断待ち再現には既存の対応fixtureを使用）。 | 終了せず既存判断を置換しない。既存判断の完了後に改めて終了可能。未再現条件は未実施と記録。 |

全試行でClose／終了要求から確定までのOPEN_ATTEMPT増分0、意図しないSAVEなし、A/B保存ファイルSHA-256不変を確認する。07-C/Dの終了経路は修正前に07-CのFAILが実機で確認されているため再検証必須。ProjectEvent::CloseRequestedの既存契約は変更しない。内部Watcher個体、各ownerのDirtyは直接観測できた場合のみ合格とする。

観測上の制約：外部のRoot状態は操作の成立証拠でありFrameworkの異常通知の代替ではない。ProviderはDirectoryノードを固定して返すだけとし、外部変更時の強制refresh、独自Root監視、判定補完は行わない。失敗・取消時のWatcher同一性、成功時のWatcher再構築／旧通知停止、3 ownerそれぞれのDirty、Opened時のFramework session等は既存デバッガ等で直接観測可能な場合にのみPASSとする。公開APIで観測できない項目は観測不能と記録し、表示や総Dirtyのみから推測しない。異常状態を再現できない試行は未実施とする。アクセス権限変更は隔離検証Projectのみを対象とし、アクセス復旧手順の確立前に実施しない。

実行方法：検証worktreeから `cargo run --example verify_save_recovery`。Verifyメニューの `saved-A`／`saved-B`／`dirty-A` はpayload編集、`Toggle Open failure` は確定失敗注入、`Register resource` は既存RegistryAccessで明示登録、`Inspect registry` は読取確認である。新規保存時のpayloadはinitialなので、各Projectの初回作成後、所定のsaved値を選び、外部からresources/registered.txtを作成し、明示登録して通常保存してから基準値を取得する。Projectスコープ参照はresourcesからの相対パスregistered.txtである。標準出力のSR-UI-03行にOPEN_ATTEMPT／OPEN_SUCCESS／OPEN_FAILED、PROJECT_EVENT／APPLICATION_EVENT、REGISTRY、PANEL_REQUESTを記録する。PANEL_REQUESTはProvider呼出回数でありWatcher callback回数ではない。RegistryはOpenイベントの次のUI更新で読取を行うため、Opened通知瞬間のRegistry観測の代替ではない。初回ソース登録後のCI・実機結果はWorkLogを参照する。

この段階では通常保存・即時Openの検証に限定する。保存世代方式、互換性／整合性判断待ちの取消と成立、Framework候補構築失敗、Framework設定の独立Dirty等は元の結合テスト手順に残す。SR-UI-03の結果だけでIT-SPEC-001全体をPASSとしない。修正後の再試験は未実施。修正前の実機結果はWorkLogを参照する。

既存部品テストの再利用：`tests/project_directory_watcher.rs`（通知、drop後通知停止、監視対象識別）、`tests/project_panel_hybrid.rs` の `pp_hyb_012_project_lifecycle_drops_stale_notifications`、`tests/registry_lifecycle_integration.rs` の REG-LIFE-001／007、`tests/resource_state.rs` のRoot状態分離。これらは部品境界の回帰確認であり、上記host結合手順の代替ではない。

## SAVE-RECOVERY-IT-SPEC-002 Save Asによる復旧
<!-- hldocs:sec_id=sec_07660ba1b8e8cd75dd124485 -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_f8ef31fd51c296a4f223131b -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_325de8e019361e4562e94098 -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_fb9237d862d88c0681d0d45a -->

### 前提条件

メモリ編集、取得可能・不能なResourceを含むProject。

### 検証内容

ルート消失後、完全保存可能な場合と欠落への明示同意がある場合を別々にSave Asし、新ルートを再Openする。保存前後の元Projectの保存内容、各ownerの保存内容、保存世代、Resource IDと参照、SavedAs通知時のCurrent Project Rootを比較する。

### 期待結果

合意対象を保存し、世代整合性とID・論理参照を維持する。確定後のみ新ルートへ切替し、両保存成立をSave As成功として既存SavedAsを通知する。完全保存と欠落保存を保存結果で区別し、欠落参照を保持する。元Projectの保存内容を変更せず、再Open後も合意済み保存内容と参照を維持する。MissingのみではDirtyを維持せず、未保存のメモリ編集に対応するDirtyは維持する。

### 実機結合テスト手順（実装後）

| 枝番 | 操作 | 合格条件 |
|---|---|---|
| 002-01 | Root消失後、登録Resourceなし・Applicationの全データがメモリにあるProjectをSave Asし、再Openする。別試行でApplication保存を失敗させる。 | 成功時は完全保存・新Root・SavedAs1回・編集内容再読込。失敗時は旧状態とDirty維持・SavedAsなし。Controller境界の先行テストはUT-SPEC-02-001/16。 |
| 002-02 | Root消失後に取得不能な登録Resourceが残るProjectでSave Asを要求し、欠落内容を確認する。別試行で同意、取消、同意外欠落、保存失敗を発生させる。 | Application / Project SAVE-RECOVERY仕様 §5〜7の同意と確定契約に従う。正常確定前のRoot切替・誤った完全保存表示・不承認時のSavedAsなし。欠落参照とIDを保持し、同意済み成功時に再Open可能。 |

既存の保存世代・Save As回帰テスト（`tests/project_save_generation.rs`、`tests/project_lifecycle_integration.rs`）も実行する。現行Open先行テストの合格だけでは欠落救出機能の合格とはしない。

## SAVE-RECOVERY-IT-SPEC-003 欠落Resourceの再出現
<!-- hldocs:sec_id=sec_f64ab56637a769b3521a84f5 -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_b45ec7593713bcc2c4590443 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_e283e27df679a175849e7347 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_0d2d5c75f41a39f64b3a6bca -->
<!-- hldocs:ref=doc-20261125-103800Z-SR03#sec_a06577628274dbec3bf1d6a2 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_f2b0b09e44dc08e0ff99d415 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_5008d87cdac12a1c65f674a9 -->

### 前提条件

欠落保存後のProject。

### 検証内容

旧ルートにのみ実体がある場合と、新ルートの同一相対パスに実体を配置した場合を比較する。再Open時のMissingのNormal検証、Framework共通検証失敗、必須検証失敗・Skipped・成功、任意警告を個別に評価する。

### 期待結果

旧ルートに依存せず、ID維持。再Open時のMissingはNormalで検証し、共通検証と全Required成功までMissingとする。これらが成功し任意警告のみなら利用可能。Panelは最新状態を反映する。

## SAVE-RECOVERY-IT-SPEC-004 Registry・検証・Panel連携
<!-- hldocs:sec_id=sec_146d3a2e5d37704116020873 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_925d45edc497a099bf3ac558 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_bd005d88f3d0d2cf0dce0421 -->
<!-- hldocs:ref=doc-20261125-103800Z-SR03#sec_789dbce32534508ad80d10ee -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_eaa877437c9d025cbb1c77eb -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_e4390c271897978f0bfd5181 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_e283e27df679a175849e7347 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_6652bb1067ba1d0e173e3e9e -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_952fc34ec9c82d85d7be6968 -->

### 前提条件

複数Resourceと階層ノード、制御可能な検証器。

### 検証内容

OS通知と利用要求を混在させ、検証を開始・完了させる。実行枠が埋まった状態で重複要求・昇格・連続High要求を発生させ、開始順と全体実行数を確認する。検証中の変更と兄弟ノードの異常も発生させる。Availableの対象変更後に新規利用要求を出し、再検証成功・失敗および実体消失確認を個別に評価する。

### 期待結果

同時実行数2以下、同一セッション・Resourceの待機1件以下、優先度・FIFO・公平性を維持し、Registry確定後に整合した状態を通知する。旧結果を表示せず、親は最高優先状態を反映する。再検証中は直近のResource Statusを維持し、Availableのみでは新規利用を許可しない。必須検証失敗確定または実体消失確認時はMissingとなる。

## SAVE-RECOVERY-IT-SPEC-005 セッション切替競合
<!-- hldocs:sec_id=sec_c8ed0183ab3d88d919a6025a -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_4ae1105c8ab0f7fb09085d79 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_925d45edc497a099bf3ac558 -->
<!-- hldocs:ref=doc-20261125-103800Z-SR03#sec_3181fc1be6108411821f5380 -->

### 前提条件

旧セッションに待機・実行要求があり、キャンセル非対応検証器を含む。

### 検証内容

検証を制御点で停止し、別Projectへ切替、Close、同一Projectの再Openを個別に評価し、旧結果を成功・失敗それぞれで返す。旧検証が実行枠を占有する間に新セッションの要求も投入する。Resource削除・検証対象無効化と結果返却の競合も評価する。

### 期待結果

終了待ちなしで切替でき、旧待機を無効化し、全体実行数2以下。旧結果・診断を新RegistryやPanelに反映せず、削除済みResource・無効化済み対象にも反映しない。

## SAVE-RECOVERY-IT-SPEC-006 非表示中の検証と再表示
<!-- hldocs:sec_id=sec_f84fa74121815efd5d6e0811 -->
<!-- hldocs:ref=doc-20261125-103800Z-SR03#sec_2500060a250655fa87951bd7 -->
<!-- hldocs:ref=doc-20261125-103800Z-SR03#sec_4f4835f994a4a8311596e8c1 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_bd005d88f3d0d2cf0dce0421 -->

### 前提条件

検証中のPanelと複数コンポーネント。

### 検証内容

非表示中に複数変更と検証開始・完了を発生させ、再表示更新中にも変更を発生させる。検証継続中の再表示と、複数コンポーネントの一部更新失敗を個別に評価する。

### 期待結果

表示専用処理停止、検証継続。再表示で最新状態を反映し、更新中の変更を失わず、更新失敗したコンポーネントのDirty Flagを保持し、成功した他のコンポーネントとは独立して管理する。Project保存用Dirtyと混同しない。

## SAVE-RECOVERY-IT-SPEC-007 保存失敗・取消
<!-- hldocs:sec_id=sec_060e9fbb2104f949d1400b9f -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_4e4603724a0a2d49b3209a73 -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_325de8e019361e4562e94098 -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_fb9237d862d88c0681d0d45a -->

### 前提条件

欠落と未保存変更を含むProject。

### 検証内容

同意なし、取消、同意外欠落、同意後の各保存対象の単独失敗、世代不整合を別々に発生させる。元Projectの保存内容と未確定先のOpen可否も確認する。

### 期待結果

未確定のまま旧ルート・メモリ・Dirtyを保持し、SavedAsを通知しない。元Projectの保存内容を変更せず、未確定先を正常な確定済みProjectとしてOpenしない。

## SAVE-RECOVERY-IT-SPEC-008 実描画と診断表示
<!-- hldocs:sec_id=sec_f3518f8ea27bb11be482182a -->
<!-- hldocs:ref=doc-20261125-103800Z-SR03#sec_3f3b2419889615f304361598 -->
<!-- hldocs:ref=doc-20261125-103800Z-SR03#sec_2e5bdc4397043b5638892b33 -->
<!-- hldocs:ref=doc-20261123-110000Z-SR01#sec_af3dda9a59d04a6f6aaf4899 -->
<!-- hldocs:ref=doc-20261125-103800Z-SR03#sec_789dbce32534508ad80d10ee -->
<!-- hldocs:ref=doc-20261125-103800Z-SR03#sec_a06577628274dbec3bf1d6a2 -->

### 前提条件

実際のPanelを起動し、複数の検証対象と診断を用意する。

### 検証内容

Theme・言語を変更し、Pendingと異なる時点で開始した複数Validatingの描画、診断確認操作、検証完了を観察する。親の状態集約、最高優先状態の子孫削除、旧診断を保持した再検証も観察する。

### 期待結果

通常の状態表示はアイコンのみで状態を識別でき、Pendingは静的、Validatingは共通位相。診断コードと翻訳可能な表示を区別し、現在診断と履歴を混同しない。親の表示は残存する自身・子孫の最高優先状態に従い、再検証中の旧診断を現行診断として表示しない。

---

[目次](../目次.md) > テスト仕様 > SAVE-RECOVERY 結合テスト仕様

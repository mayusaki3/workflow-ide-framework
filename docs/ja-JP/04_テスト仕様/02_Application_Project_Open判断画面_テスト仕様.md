<!--
HLDocS:LLM-MANAGED
doc_id: doc-20270101-kairi-project-open-decision-ui-tests
lang: ja-JP
canonical_title: Application / Project Open判断画面 テスト仕様
document_type: testspec
canonical_document: true
-->

[目次](../目次.md) > [テスト仕様](../目次.md#テスト仕様) > Application / Project Open判断画面 テスト仕様

# Application / Project Open判断画面 テスト仕様

## 1. 対象・位置付け

[Application / Project仕様 §2.12](../02_仕様/02_Application_Project.md#212-open-project) のOPEN-UI-REQ-01〜07および承認済み[Open判断画面 表示設計](../02_仕様/02_Application_Project_Open判断画面_表示設計.md)を対象とする。PR #8の基準コミットは `316cd0013f7b93aaf2a58f09d789391cd5ccda93`。初期状態はテスト仕様作成段階であり、全件未実施とする。

既存のOpen検査結果・確定処理を変更せず、候補情報、理由、詳細表示、続行／取消、日英表示の正しさを検証する。既存Controller/Adapterの仕様テストを置き換えず、実際の判断画面への接続と描画、操作による回帰を追加検証する。

- OPEN-UI-UT-01〜22：単体・headless UI自動テスト（22番号）。
- OPEN-UI-IT-01〜08：Windows実機結合テスト（8番号）。
- 番号内の列挙条件・組合せは独立試行とし、1番号内の一部成功を全条件成功としない。分割実装する場合も親番号と枝番で結果を追跡できること。
- テスト実装開始前に本仕様を確認する。テスト先行作成・修正前の失敗確認（RED）後に製品実装し、実装後に全件再検証する。

## 2. 共通前提・検証方法

### 2.1 テストデータ

- Current Project A（metadata名 `Project-A`、Root A、保存済みpayload `saved-A`、未保存値 `dirty-A`、3 owner Dirtyを制御可能）と候補Project B（metadata名 `Project-B`、Root B、保存済みpayload `saved-B`）を使用する。Rootの末尾名はmetadata名と意図的に異なる場合を含める。
- `ProjectContext` と `ProjectOpenResult` は現存する型を使用する。表示の独立確認では各型の組合せをfixtureとして用い、実際のOpen・取消・確定検証ではControllerに保存済みProjectを検査させた正規の候補を使用する。作為的に構築したresultを確定用の正規候補として扱わない。
- 正常な基準値は `FrameworkSettingsOpen::Loaded`、`ProjectDataCompatibility::Compatible`、`ProjectDataConsistency::Consistent`、`PendingResourceOperationOpen::None`。異常値は必要な項目だけ差し替える。
- Save IDは相互に異なる既知の文字列、reasonは種類ごとに異なる既知の文字列、operation_id・kindは既知の値とする。空文字列、None、長い文字列、日本語を含むパス・reasonを必要な条件で使用する。Resource journalのApplication payloadには表示されないことを識別する専用の検証値を設定する。
- 実ファイルが必要な試行では、テスト用に複製・作成したProjectだけを操作する。Windows実機の保存データ、ログ、画像、比較基準は `D:\WORKPLACE\M1SH\DEV\Backups\workflow-ide-framework\OPEN-UI\` 配下の試行別ディレクトリに保持し、既存SR-UI-03-EXITの証拠および利用者Projectを変更しない。
- 実機用の既存 `examples/verify_save_recovery.rs` は現状Compatible/Consistentを返す。Application固有の結果を再現するため、後続の検証用Application側で互換性・整合性の検査結果を制御できるfixtureを用意する。現行製品に検証用Public APIを追加しない。通常検査自体のエラーと判断が必要なresultを区別する。

### 2.2 自動テスト方針

既存 `src/application_exit_tests.rs` のcrate内部headless fixtureとEvent・root viewport commandの観測方式、および `tests/project_open_commit.rs` の実Controller／Adapter境界の検証方式を参照する。実際のFrameworkHost判断画面を描画・操作し、表示テキスト、表示／非表示状態、実際のボタン操作を検証する。独立したテスト専用UIの結果を製品UIの合格条件にしない。純粋な表示組立処理を内部で分離する場合も、実際の描画から呼ばれる処理を対象とする。

日英の期待文字列は表示設計 §4、§7の固定値を独立した期待値として比較する。製品側翻訳の結果をそのまま期待値に使わない。現行Localizationはprocess-global状態を持つため、ロケール切替は他テストに干渉しない形で検証し、両言語のresource内容と実描画への接続を確認する。相対パスの異常条件は共有カレントディレクトリを書き換えない制御可能な方法で再現する。新しいテスト用公開状態・APIは設けない。

Open判断待ちの状態観測には、候補context/result/confirmed_dirty、Current Project session、metadata、settings、Registry、Application管理値、3 owner Dirty、未保存通知、Adapterの検査／確定／保存呼出、Application／Project Eventを使用する。実ファイルを使う場合は保存済み内容とファイル一覧を比較する。headlessで観測できない実Watcher個体・OSイベント・実描画の可読性は実機検証と区別する。

## 3. 自動テスト（OPEN-UI-UT）

### 3.1 候補情報・パス

| テスト番号 | 前提・操作 | 期待結果 |
|---|---|---|
| OPEN-UI-UT-01 | AがCurrentでBが判断待ち。metadata名とRoot末尾名が異なる条件、A/Bが同名でRootが異なる条件、CurrentなしでBを開く条件を個別評価。 | 表示名は候補Bのproject_file.project.nameと一致。RootはBから取得し、AやRoot末尾名から推測しない。同名ProjectをRootで区別できる。 |
| OPEN-UI-UT-02 | OSに対応する絶対Root（空白・日本語を含む）、通常保存／保存世代方式のRootとdata_contextが異なる候補を個別評価。 | Open対象Rootのフルパス全体を表示。generation内のdata_contextを表示しない。元の候補contextを変更しない。 |
| OPEN-UI-UT-03 | 相対Rootで既存の基準ディレクトリを取得可能／取得不能の条件を個別評価。対象が存在しない絶対Root表記も評価。 | 取得可能時は表示目的の絶対パス、取得不能時は取得不能の明示と元Root表記を確認。表示のために再検査・canonicalize・候補Root変更を行わず、既存のOpen可否と一致する。 |

### 3.2 個別判断理由（正常基準から1項目だけ変更）

正確な定型文は表示設計 §4（OPEN-UI-R01〜08）に従う。既定値使用文は同節に従う。詳細情報の確認は初期折りたたみと展開後の両状態で実施する。この表の続行可否は判断結果単独に対する既存の条件であり、Controller確定後の成功を保証しない。

| テスト番号 | 前提・操作 | 期待結果 |
|---|---|---|
| OPEN-UI-UT-04 | R01 MissingUseDefaults | R01の共通説明と続行時のFramework既定値使用を表示。他の理由・詳細展開項目なし、続行可能。 |
| OPEN-UI-UT-05 | R02 InvalidUseDefaults { reason } | R02と既定値使用を通常表示。非空reasonは詳細の展開時のみ元文字列を表示。続行可能。 |
| OPEN-UI-UT-06 | R03 SaveIdMismatch { project_save_id, framework_save_id } | R03と既定値使用を通常表示。両IDは初期非表示、展開すると正しいラベルで各値を完全表示し取り違えない。続行可能。 |
| OPEN-UI-UT-07 | R04 Converted | R04、非空のApplication reasonを通常表示。既定値使用文およびOpen完了・保存済みを示す誤表示なし。続行可能。 |
| OPEN-UI-UT-08 | R05 Incompatible | R05、非空のApplication reason、Open不可を通常表示。続行不可、キャンセル可能。 |
| OPEN-UI-UT-09 | R06 Inconsistent の can_open=true／false | R06、非空のApplication reasonを通常表示。can_open=trueは続行可能、falseはOpen不可説明を表示し続行不可。キャンセルは常に可能。 |
| OPEN-UI-UT-10 | R07 Pending の journal に6種類のkindとoperation_idを個別設定 | R07を通常表示、詳細展開時のみ正しい操作IDとローカライズされた操作種別を表示。Application journal payloadは展開時も非表示。Resource異常単独では続行可能。 |
| OPEN-UI-UT-11 | R08 Invalid { reason } | R08を通常表示、非空reasonを詳細展開時のみ元文字列で表示。R07の操作ID・種別を誤表示しない。Resource異常単独では続行可能。 |
| OPEN-UI-UT-12 | R04/R05/R06それぞれのreason=None、Some(空文字列)、Some(非空文字列)、handled=false/trueを全組合せで評価。R06はさらにcan_open=false/true、can_recover=false/trueを全組合せで評価。 | 全条件で共通説明を表示し、非空reasonだけを通常表示へ追加・非翻訳。handled/can_recoverで理由を抑止したり、独自の続行条件・復旧操作を追加したりしない。R05は常に不可、R06はcan_openに従う。 |

### 3.3 全判定組合せ・詳細表示・多言語

| テスト番号 | 前提・操作 | 期待結果 |
|---|---|---|
| OPEN-UI-UT-13 | §4の108組合せを全件評価。 | 正常1件では判断画面を要求しない。他107件では該当理由をすべて・各1回・定義順に表示し、非該当理由・誤った既定値使用文を表示しない。続行可否は独立期待表と既存open_can_continue()に一致する。特にR05/R06の同時拒否でも双方の理由を表示する。 |
| OPEN-UI-UT-14 | R03とR07、別試行でR02とR08を同時発生させ、各詳細を展開・折りたたみ・再展開。R02/R08の空reason、詳細なしの理由も個別評価。 | 初期は全詳細が折りたたまれ、各項目を独立に切替可能。非空の詳細のみ存在し、詳細がない理由に展開項目なし。値・対応関係は変わらず、Open不可・既定値使用等の通常説明は常時確認可能。 |
| OPEN-UI-UT-15 | 詳細展開状態で複数frame描画し、取消→同一候補再検査および別候補Openを個別評価。さらに新規UIセッションで再表示。 | 同じ判断内のframe更新で利用者の展開状態を保持できる。新しい判断開始時には折りたたみへ戻る。候補A/B間で詳細値を混同しない。設定／Project保存／再起動後に展開状態を引き継がない。候補、Dirty、Event、Adapter呼出に副作用なし。 |
| OPEN-UI-UT-16 | ja-JP/en-USをそれぞれ使用し、R01〜08、R06の可／不可、R07の全6種、詳細・対象・操作ラベル、通常のタイトル・キャンセル、パス取得不能表示を確認。 | 定型文・全ラベルは選択言語のresourceから得られ、未定義keyや意図しないfallback・旧「復旧用の既定値で開く」ボタンを表示しない。元のProject名・Root・ID・reasonは変更／自動翻訳しない。パス取得不能の通知も選択言語に対応。 |

### 3.4 既存経路の回帰

| テスト番号 | 前提・操作 | 期待結果 |
|---|---|---|
| OPEN-UI-UT-17 | 判断なしの正常Open、検査エラー（有効なresultなし）、pending_openなしを実際の処理経路から個別評価。 | 正常Openや既存エラー画面に新しい判断画面が混入しない。正常Openは既存確定・Opened契約のまま。検査失敗では既存エラー通知、確定／Openedなし。 |
| OPEN-UI-UT-18 | 実Controller検査でR05、R06(can_open=false)、両方同時の正規候補を用意し、無効ボタン領域のクリック等で続行を試みる。 | いずれも実ボタン無効、クリックでaccept_open／Adapter確定／Openedなし。候補と旧状態を保持、キャンセル可能。 |
| OPEN-UI-UT-19 | 実Controller検査で続行可能な正規候補を生成。詳細を展開した場合としない場合、続行時の確定成功／Adapter失敗／検査後の保存metadata変更による既存条件での候補拒否を独立評価。 | 続行前は候補未確定、変更なし。続行では保持済み候補context/result/confirmed_dirtyを既存accept_openに渡す。成功時のみ新状態へ切替・Opened 1回。Adapter失敗は確定試行1回で旧状態維持、候補検証拒否はAdapter確定0回。両失敗では既存エラー通知・Openedなし。再操作で旧候補を二重確定しない。暗黙のSaveなし。 |
| OPEN-UI-UT-20 | 同一Rootおよび別Rootの判断待ち（続行可能／不可を個別評価）で詳細を操作してキャンセル。取消済み候補の再確定を試み、その後再検査。 | 実UIのpending_open解除とControllerのdiscard_pending_open成立。取消済み候補の直接再確定は拒否される。旧metadata/session/settings/Registry/Application編集・Dirtyを保持。候補検査をやり直すまで確定不可。追加確定／Save／Opened／Closedなし。 |
| OPEN-UI-UT-21 | Open判断待ち（詳細折りたたみ／展開、続行可能／不可それぞれ）にroot viewport終了要求、メニュー終了、Alt+F4を個別入力。重複要求も試行。判断取消後に再要求。 | 既存APP-EXIT-UT-08の契約を維持：判断待ちを上書きせず、終了を受理しない。CloseRequested/Closing/Closed・root Close指示の増分0。必要なOS CancelCloseは既存経路で行う。候補・表示理由・詳細状態・旧編集/Dirtyを保持。取消後の再要求は共通終了処理で受理可能（Dirtyに従い確認）。 |
| OPEN-UI-UT-22 | metadata/Framework/Applicationの単独Dirty、複数Dirty、未同期Application編集の各条件でOpenを要求。既存Dirty確認を取消／承認し、承認後のOpen判断を取消／続行して成功・失敗を個別評価。 | Dirty確認が先行し、取消時には候補確定なし、旧Project維持。破棄承認だけでDirtyを消去しない。次のOpen判断は候補の情報を表示。判断取消・確定失敗では旧状態維持。成功時のみ既存の確定とOpened 1回。暗黙のSave、新規確認経路なし。 |

## 4. 判定組合せ表（OPEN-UI-UT-13）

下記4軸の直積を生成する。同一axis内の複数variantを同時に設定しない。R06のcan_openだけは既存の可否に影響するので独立した状態として扱う。他flag・reason内容はUT-12その他の個別テストで網羅する。

| 軸 | 状態（代表入力） | 理由ID（正常時なし） |
|---|---|---|
| F（Framework） | F0 Loaded / F1 MissingUseDefaults / F2 InvalidUseDefaults / F3 SaveIdMismatch | なし / R01 / R02 / R03 |
| C（互換性） | C0 Compatible / C1 Converted / C2 Incompatible | なし / R04 / R05 |
| S（整合性） | S0 Consistent / S1 Inconsistent(can_open=true) / S2 Inconsistent(can_open=false) | なし / R06 / R06 |
| J（Resource journal） | J0 None / J1 Pending / J2 Invalid | なし / R07 / R08 |

- 全件数：4 × 3 × 3 × 3 = 108件。F0/C0/S0/J0の正常1件は判断画面なし。残り107件は判断画面の理由組合せを検証する。
- 続行可否：C2またはS2なら拒否、それ以外は許可（正常状態は画面を表示しない）。全108件の内訳は許可48件・拒否60件。判断画面がある許可は47件、拒否は60件。
- 各軸の対応表を独立した期待値とし、F → C → S → Jの順にIDを並べる。表示実装が生成する同じ理由関数を期待値の生成に流用しない。
- F1/F2/F3のいずれかのみでFramework既定値使用の説明が存在する。他軸だけの異常では存在しない。理由は最大4件同時に表示する。R05/R06とFramework/Resource異常の同時発生時も、拒否の説明を追加し全理由を保持する。
- 各結果の識別番号は `OPEN-UI-UT-13-Fx-Cx-Sx-Jx`（xは該当状態番号）とし、失敗を一意に識別できるようにする。

## 5. Windows実機結合テスト（OPEN-UI-IT）

実機検証は自動テスト・実装後に行う。各試行は隔離したProjectコピーを用いて開始前の状態を確定し、故障注入後の比較基準（ファイル一覧・SHA-256、意図的な欠落を含む）を採取する。故障注入そのものとOpenによる変更を区別する。元のA/Bも保全する。画面、使用言語・Theme、入力操作、Event/Adapterのログ、終了状態を記録し、各操作前後で比較する。

| テスト番号 | 操作 | 合格条件 |
|---|---|---|
| OPEN-UI-IT-01 | R01〜R03を各々独立して再現し候補BをOpen選択。R03では両IDの詳細を展開→折りたたみ。それぞれ取消してAに戻る。 | 候補名・フルパス、各固有理由、既定値使用、R02/R03の詳細が設計どおり。候補未確定、取消後Aを保持。追加確定／Opened／Saveなし、保存基準一致。 |
| OPEN-UI-IT-02 | 検証用Application AdapterでR04、R05、R06(can_open=true/false)とR05/R06同時拒否を実際の検査結果として返す。reasonあり／なしを個別試行し、拒否状態で続行操作を試み取消。 | 共通説明とApplication提供理由が通常表示され、両方拒否は双方表示。拒否時続行は操作不可、キャンセル可能。未確定・取消時に旧状態とファイルを保持。既存07-G3では未検証だったApplication固有の判断を実機で確認する。 |
| OPEN-UI-IT-03 | R07/Pending（6種の操作のうち実機で正規に再現可能な種別）とR08/Invalidを別試行で発生。詳細を展開・折りたたみして取消。 | Journal状態を区別、正しいID・種別・異常理由を詳細表示、payload非表示。Open判断中の操作でjournalを更新・復旧せず、候補確定／Saveなし。実機で再現不能な種別は未実施としUT-10の全6種とは区別する。 |
| OPEN-UI-IT-04 | Framework異常、Application互換性／整合性異常、Resource異常が同時にある候補を開く。続行可能な組合せと拒否を含む組合せを別々に検証。複数の詳細を順次開閉する。 | 最大4理由を正しい順序で確認可能。致命理由とその他を同時表示。必要な説明が詳細の開閉に左右されず、判断可否と取消の可否が正しい。 |
| OPEN-UI-IT-05 | ja-JP/en-US、既存の明／暗Themeで実画面を確認。長いProject名、Root、reason、長い詳細値、複数理由を用い、サポートされる小さいウィンドウでも確認。独立した新しい候補を開き直す。 | 全文を確認可能で、文字欠け・操作不能なし。続行可能時は続行、不可時もキャンセルに到達可能。日英のラベル・理由、元データそのままの表示、初期折りたたみを確認。 |
| OPEN-UI-IT-06 | Dirty AでBをOpen選択。既存Dirty確認取消、破棄承認後の判断取消、続行成功、Adapter確定失敗の各試行。R01〜R03の続行成功も個別に試行。 | 既存Dirty確認順序、取消/失敗時のA保持、成功時のみB確定・Opened 1回、Framework既定値使用時のFramework Dirtyと保存不変性を確認。明示承認後でも暗黙保存なし。 |
| OPEN-UI-IT-07 | SR-UI-03-07-G3を拡張し、判断待ちで詳細折りたたみ/展開、Open可能/不可を個別に設定。×・Alt+F4・メニュー経由の終了要求と再要求を試み、判断取消後に終了要求。 | 判断待ち中の終了要求を既存契約どおり受理せず、候補情報・理由・詳細状態を保持し、Application CloseRequested/Closing/Project Closedおよび追加確定/Saveなし。取消後に通常終了が可能（Dirty確認に従う）。メニュー項目が既存モーダル制御で無効な場合は無効を確認、実際に要求を送信できなかった経路と区別して記録。 |
| OPEN-UI-IT-08 | 正常Open、検査失敗、候補取消後の再検査、同一Rootの開き直しを別試行。新規判断画面・既存Project Panel/監視の動作を確認。 | 正常Openで判断画面なし、検査失敗は既存エラー、旧候補は再使用されない。成功時に既存Opened/監視対象切替が成立し、取消・失敗で旧Project保持。実機観測範囲を明示。 |

### 5.1 実機準備（OPEN-UI-IT-01-00）

実装・整形後CI合格済みの製品基準commit `2d2242a06846dbc198cf01dbbeb12184dea587bc` を検証用detached worktreeに固定する。Windowsの共通Backup root `D:\WORKPLACE\M1SH\DEV\Backups\workflow-ide-framework\OPEN-UI\IT01-<日時>\` 配下へsource、target、projects、baseline、準備transcriptを分離配置する。既存SR-UI-03-EXITのsource、成果およびProject-A/Bは更新・削除しない。

- 既存 `examples/verify_save_recovery.rs` は実AdapterのCompatible/Consistent、実Event、状態保持・Registry観測を提供するためIT-01に使用可能。IT-02以降のApplication固有の判定結果を要する試行は、別途検証用Adapterの対応を設計・確認する。既存製品APIを追加しない。
- 旧A/Bの通常保存ファイル、payload、Application ID、metadata名、save_id、commit pointerおよびpending journalなしを確認する。旧baseline CSVの内容を提示し、相対パスによる全ファイルSHA-256一覧を採取する。
- 新しいProject-A/Project-BおよびProject-B-R01/R02/R03（Bの独立コピー）を作成し、全ファイルの相対パス・サイズ・SHA-256を元と比較する。フォルダ名とProject metadata名を区別し、候補の表示名はmetadataのProject名を期待する。故障注入は本準備完了後に個別実施する。注入前後の比較基準を別々に保存する。
- ソースのHEAD、tracked変更なし、Git/Rust/Cargo版本、`cargo build --example verify_save_recovery --target-dir <隔離target>` の成功、実行ファイルの存在・SHA-256、生成されたCargo.lockのSHA-256を記録する。Cargo.lockは現行リポジトリの管理対象外であるため、旧worktreeのlockを流用しない。実機画面起動・故障注入・保存は本準備には含めない。
- 旧A/Bの準備前後の全ファイル一致と新しい5コピーとの一致を確認し、利用者ログを受けてからIT-01-R01を開始する。既存検証結果の保全を優先し、元Projectの欠落・差異・実行中の検証Application・作業先衝突は中断条件とする。

### 5.2 IT-02 検証用Application Adapter対応（A案承認済み）

IT-01完了後に実施するApplication固有の判断のため、利用者承認により既存の実機検証example `examples/verify_save_recovery.rs` に**検証用の任意プロフィール**を追加するA案を採用する。別exampleを新設し同じ状態観測を重複実装するB案は採用しない。既存のAdapter・実Event・Payload・Open回数・Registry/Panel観測を再利用する。公開API、製品検査ロジック、保存形式、Localization、旧検証バイナリは変更しない。検証用コードのテスト設計（§5.2.3）→テスト配置→実装の順に進む。テストおよび実装は未配置。

#### 5.2.1 検証fixtureと判定の供給

- Application所有領域 `application/open_decision_probe.toml` を検証用exampleだけが読み取る。ファイルが存在しない場合は既存挙動（実payload読取、Compatible／Consistent）を維持する。これは正式Project仕様の追加ファイルではない。
- TOMLは既存依存のserde/tomlで厳密に解釈する。必須の非空case識別子、互換性・整合性の各kindと既存enumに対応する属性のみを許可する。未知kind・未知属性、必須属性欠落、TOML解析失敗・NotFound以外の読取失敗は検証fixture異常として明示的にErrorを返す。正常扱いへのフォールバックはしない。reason未設定はNone、文字列指定は変更せずSome（空文字も可）。正常kindには異常用属性を設定しない。
- `inspect_project_data` と `check_project_consistency` は既存のread_payload検査を維持し、候補contextの同じプロフィールからそれぞれ実際の公開 `ProjectDataCompatibility`／`ProjectDataConsistency` を返却する。検査は読取専用、active payload・Root・Dirty・Registry・永続ファイル・保存処理に変更なし。Convertedは変換報告の模擬結果であり実データ変換はしない。
- 各検査でプロフィールのcase、候補Root、実返却値（reasonとflagsを含む）を識別可能なログに追加する。ファイルなしの既存ログと意味は維持する。Open／Save／Project・Application Eventの観測は既存処理を使い、自動生成しない。判定結果をFramework内部から直接注入しない。
- 旧IT-01のsource、exe、Cargo.lock、ログ、projectsと比較基準は保全する。承認・実装・CI確認後の検証用commitをIT02専用detached worktree・target・appdata・日時付きBackup rootに固定し、IT-01で保全済みの正常な元A/BからAとケース別Bの独立コピーを作る。Bにだけプロフィールを追加し、全ファイルの注入前／注入後マニフェストを保存する。各試行を別processで実施し、現行Project-Aを通常Openしてから候補を選択する。

プロフィール例（検証用、R06続行不可・理由あり）：

```toml
case = "OPEN-UI-IT-02-07"

[compatibility]
kind = "compatible"

[consistency]
kind = "inconsistent"
reason = "IT-02: Application data is inconsistent."
can_open = false
can_recover = true
handled = false
```

互換性kindは compatible／converted／incompatible、整合性kindは consistent／inconsistent。converted/incompatibleにhandled必須、inconsistentにcan_open/can_recover/handled必須とする。reasonは異常kindで任意。両軸が正常なプロフィールも明示的に検証可能とする。fixtureの解析・マッピング・読取専用性・ファイルなし／異常経路を対象とする番号付き単体テストの詳細設計はA案承認後に先行作成する。

#### 5.2.2 IT-02 実機試行番号

| 番号（OPEN-UI-IT-02-） | 互換性 | 整合性 | Application reason | 続行 |
|---|---|---|---|---|
| 01 | Converted | Consistent | 互換性あり | 可 |
| 02 | Converted | Consistent | なし | 可 |
| 03 | Incompatible | Consistent | 互換性あり | 不可 |
| 04 | Incompatible | Consistent | なし | 不可 |
| 05 | Compatible | Inconsistent(can_open=true) | 整合性あり | 可 |
| 06 | Compatible | Inconsistent(can_open=true) | なし | 可 |
| 07 | Compatible | Inconsistent(can_open=false) | 整合性あり | 不可 |
| 08 | Compatible | Inconsistent(can_open=false) | なし | 不可 |
| 09 | Incompatible | Inconsistent(can_open=false) | 両方あり | 不可 |
| 10 | Incompatible | Inconsistent(can_open=false) | 互換性のみ | 不可 |
| 11 | Incompatible | Inconsistent(can_open=false) | 整合性のみ | 不可 |
| 12 | Incompatible | Inconsistent(can_open=false) | 両方なし | 不可 |

合計12独立試行。handled=false、inconsistent時can_recover=trueに固定し、復旧操作が追加されないことを確認する。他flag・空reasonの全組合せは既存UT-12の対象と区別する。reasonは英語等の明確に識別できるApplication独自文言を用い、通常表示で原文のまま表示されることを確認する。各試行でmetadata名Project-B、候補Root、該当する全定型理由・reason、既定値使用説明なし（Framework正常）、技術詳細欄なしを確認する。拒否時はOpen不可文と無効の続行ボタンを実際に操作しても確定されないことを確認する。可能時はボタン有効を確認し、IT-02はすべて取消する（続行成功の試行はIT-06）。全ケースで判断前後A・saved-A・1/1・Registry・状態保持を確認し、追加OPEN_ATTEMPT/OPEN_SUCCESS/Opened/SAVEなし、終了後の全ファイル一致・実Eventログ・画面を記録する。実機12試行は未実施。

#### 5.2.3 検証用Adapter単体テスト設計（OPEN-UI-PROBE-UT、2027-01-02）

A案の承認を受け、fixtureの読み取り・厳密な構文/意味検証・公開enumへの変換・状態保全を実機12試行に先立って検証する。テスト対象はexample専用処理であり、既存OPEN-UI-UT/COV（Framework製品側）を変更・置換しない。

**設計上の具体化**：プロフィールのcaseは非空かつ空白のみではない文字列とする（内容は変換せずログに使用）。serde/tomlによる厳密なスキーマ、kindごとの許容属性、必須flag、reasonのNone/Some("")/Some(非空)の区別を実現する。設定のファイル不存在のみ従来動作とし、解析・検証エラーは `io::ErrorKind::InvalidData`、ファイルの他の読取エラーは元のkindを維持する。エラーには候補Rootまたは設定ファイルのパス・原因が識別可能な情報を含める。read_payloadの既存エラー種別は維持し、プロフィールが正常でもpayload検査を免除しない。個別の検査呼出ごとに候補contextのファイルを読み取り、別候補または以前の検査結果を再使用しない。GUI試行中は外部からプロフィールを書き換えない。公開APIから渡される適切なデータの判断を行うもので、実際の変換・修復処理を行わない。

| 番号（OPEN-UI-PROBE-UT-） | 検証内容 | 合格条件 |
|---|---|---|
| 01 | プロフィールなし・正常payload。Aの既存経路 | inspectはCompatible、checkはConsistent。既存の状態・ファイルを保持。 |
| 02 | 明示的に両軸正常なプロフィール | Compatible/Consistent。必須caseを持つ正常プロフィールも受理。 |
| 03 | Converted：reason未設定／空文字／非空（日本語・Unicode・改行含む）×handled true/false（6条件） | 戻り値の型・reason Optionと原文・handledが期待値と完全一致。整合性は独立してConsistent。 |
| 04 | Incompatible：03と同じ6条件 | Incompatibleの各属性と独立整合性が完全一致。 |
| 05 | Inconsistent：上記3 reason条件×can_open×can_recover×handled各true/false（24条件） | Inconsistentの全属性が完全一致。互換性は独立してCompatible。 |
| 06 | §5.2.2のIT-02-01〜12を実プロフィールとして供給 | 実Adapterの両検査結果、各reason、全flagsが独立した期待値と一致。二重異常でも片方を失わない。 |
| 07 | 必須case欠落／空文字／空白のみ／非文字列、必須tableの各欠落、未知top属性 | 各条件で両メソッドがInvalidData（候補パス・解析/検証原因を識別可能）。正常へfallbackしない。 |
| 08 | 互換性・整合性それぞれの未知kind、kind欠落/型異常、未知属性、正常kindに異常用属性、異常kindで必須flagsの各欠落/誤型、reasonの型異常、重複key | 各軸を個別に異常化し両メソッドがエラー。未知属性や不正値を無視せず、片方の異常を隠さない。実際のエラー種別はInvalidData。 |
| 09 | 不正TOML、非UTF-8のプロフィール、プロフィール名がディレクトリでNotFound以外の読取エラー | 両メソッドがエラー。解析/UTF-8はInvalidData、ディレクトリ等の読取失敗は元のio kindの保持（OS固有kindに固定しない）。不存在のみ正常fallback。 |
| 10 | payload欠落、空、空白のみ、不正UTF-8、ディレクトリ。プロフィールなし／正常有り | 両メソッドが既存read_payload経路のエラー。プロフィールで読み取り要件を迂回しない。 |
| 11 | 同一AdapterでA→B1→B2→Aを順に検査し、別試行で同一候補プロフィールを検査間にテスト側から差替え | 実際の各候補contextの値が返り、他候補/旧検査のキャッシュが混入しない。 |
| 12 | UT-01〜11の正常・異常検査前後で状態・ファイルを比較 | active payload、root、fail_open、open_attempts/successes、registry_request、status snapshotが不変。A/Bの全相対パス・ファイルバイト・意図的な欠落が一致。検査中にOpen、Save、変換・修復を行わない。製品Controller/Dirty/Eventは既存UTおよび実機で別に観測する。 |
| 13 | 既存open_project_dataの成功、fail_open有効時の失敗、payload読取失敗。プロフィールなし／続行可能プロフィールを使用 | 従来の成功時のみpayload確定、attempt/successカウンタ・statusの更新、失敗時payload保持、ファイル不変。Controllerの可否判定を迂回した拒否試行の根拠にしない。 |
| 14 | 既存save_project_dataおよびsave_project_data_asの明示呼出（プロフィールなし／あり） | application/payload.txtのみが従来どおり書き込まれ、戻り値data_versionは従来値None、プロフィール・他ファイル不変。検査自身がSaveを発行していないことは12で別に検証。 |

14番号を識別可能な独立testとする。表中の条件組合せには番号＋subcase IDを付け、表の複数条件は全条件を実行して個別結果を集約する。UT-07/08では各属性についての個別異常と、正常kindに対応しない属性を個別に再現し、未知kindや片方だけのエラーで正常結果を返す実装を検出する。UT-12は他ケース共通の状態・バイト比較に加え、正常／異常プロフィールを含む独立の代表試行を持つ。

**テスト配置と先行RED**：

- `examples/verify_save_recovery.rs` の末尾に `#[cfg(test)]` のテストmodule宣言を追加し、`examples/verify_save_recovery/open_decision_probe_tests.rs` に14番号のテストを配置する案。exampleから参照するprivateな `ProbeAdapter` と既存public traitのinspect/check/open/saveを実際に呼び出し、独立したTOML文字列とenum期待値を与える。テストは新設予定の解析APIをまだ呼ばず、実装の未定義symbol・コンパイル失敗をREDと扱わない。追加依存は不要。
- 実GUIを起動しない。既存 `ProjectContext::new`、`StatusHandle::new` とregister/snapshotで実Adapterの独立状態を構成する。合成fixtureは各テスト固有の短命ディレクトリだけに用意、元Project・実機証跡にはアクセスしない。UT-12のファイル比較は暗号ハッシュの代用ではなく短命fixtureの実バイト一致を直接確認する。実機ログおよび実機バックアップは共通Backup rootを維持。
- テスト作成後、現行exampleがプロフィールを認識しないため判定値・エラー期待値の不一致を確認する。従来の動作に対する合格は許容。期待値不一致とfixture不成立、コンパイル/環境エラーを分離する。新設処理の未実行枝は実装の詳細確定後に補完番号を追加する。
- 明示的な実行コマンドは `cargo test --example verify_save_recovery -- --nocapture`。既存全ターゲットの実行結果と合わせて3 OS、fmt/Clippyを確認する。追加したexample側処理の全関数・実行可能行・分岐について測定可能な実行結果を確認し、100%要求を維持する。coverage計測がexampleテストを実行・集計していることをログ・reportで確認（含まれない場合はexample明示実行で補う）。ライブラリ全体の100%未達・branch/MC/DC未計測と区別し、未計測を合格扱いしない。
- case・root・実返却値の追加ログはIT-02-01〜12の実ログで確認する。行・分岐の未網羅を残す場合は追加番号と理由を記録し、テスト要求を緩和しない。

今回はテスト設計の記録までとし、利用者承認後にテストコードだけを配置する。製品・exampleの実装変更と実機ビルドは先行テスト確認後の工程。

#### 5.2.4 単体テスト先行配置（2027-01-02）

利用者の§5.2.3承認に基づき、PR #8 HEAD `8c083e6002d9adaca686c81afcc694792b8948d2` を基準に `examples/verify_save_recovery/open_decision_probe_tests.rs` へOPEN-UI-PROBE-UT-01〜14を配置した。検証example本体には末尾の `#[cfg(test)]` module宣言だけを追加し、非テスト時の挙動・既存Adapter処理を一切変更しない。製品コード、公開API、Cargo.toml、既存CI、既存UT/COVの変更なし。

| テスト番号 | 配置したsubcase数 |
|---|---:|
| 01・02 | 各1 |
| 03・04 | 各6 |
| 05 | 24 |
| 06 | 12 |
| 07 | 8 |
| 08 | 46 |
| 09 | 3 |
| 10 | 10 |
| 11 | 2 |
| 12 | 4 |
| 13 | 6 |
| 14 | 4 |
| 合計 | 133 |

各subcaseは番号と条件IDを明示し、期待値不一致を集約する。期待値は公開enum、独立TOML入力、既存ioエラー種別に基づく。fixture setup/観測不能によるpanicと期待値不一致は区別する。各inspect/check呼出直後にactive状態・実StatusHandle snapshot・全ディレクトリとファイルバイトを比較する。UT-11は候補切替に加えてinspectとcheckの間に同一候補プロフィールをテスト側で差替え、キャッシュ混入を検出する。UT-07〜09の原因確認はパス表記自体を除外し、エラーの原因文字列も要求する。UT-13/14は既存公開traitの実処理を直接呼ぶ回帰テストであり、Controller/UIの拒否条件を判定しない。

作業環境にはRust toolchainがない。14個の `#[test]` 宣言とテスト範囲を静的に照合し、別のTOML解析器（Python tomllib）で正常reason/flag 36条件とIT-02の12プロフィールの構文を確認した。Rustコンパイル、fmt、Clippy、RED/GREEN、coverageは未確認。133 subcaseは配置数であり合格数ではない。次工程でCI結果を確認し、exampleテストが実際に実行されたかをログで照合する。必要時は明示exampleテスト実行を追加する。製品/検証用Adapterの実装は先行RED確認・利用者承認後。実機IT-02〜08、全体100%達成は未完了、develop未マージ。

#### 5.2.5 検証用Adapter先行RED確認・整形（2027-01-02）

対象コミット `da3a5000d0d0ee1feee0f435deb89d0dfed2dd8b`。[Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53244731373)、[Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53244731387) の実ジョブログを比較した。

| 環境（job ID） | 既存テスト | PROBE-UT PASS | PROBE-UT RED |
|---|---:|---:|---:|
| Windows (164887958709) | 407/407 | 5/14 | 9/14 |
| Linux (164887958764) | 407/407 | 5/14 | 9/14 |
| macOS (164887958608) | 407/407 | 5/14 | 9/14 |
| coverage (164887958330) | 407/407 | 5/14 | 9/14 |

既存library 113、その他294、各環境の総実行421件（412 PASS/9 RED）。実exampleテストが `--all-targets` で実行されることをログから確認。PROBE-UT-01、02、10、13、14はPASS（既存正常/エラー・Open/Save回帰）。03、04、05、06、07、08、09、11、12はRED。

4ログで不合格subcase IDの集合109件が完全一致した。合格subcaseは24件（合格5番号の22条件、UT-12の正常2条件）。不合格内訳は03=6、04=6、05=24、06=12、07=8、08=46、09=3、11=2、12=2。全133条件の実行をテスト別集約結果から確認した。失敗は未実装プロフィールのため期待する異常型・エラーに対してCompatible/Consistentが返ることによる期待値不一致。状態・バイト比較の不一致、fixture構築失敗、コンパイルエラーをREDとして数えていない。9番号のpanicはsubcase結果集約assertによる。

Clippy (164887958320) PASS。fmt (164887958795) は新規テストコードのみ23 hunkの差分でFAIL。実ジョブログのrustfmt差分を当該Blob `58e144900c4dcbb4519cc056c3ccfcdb82249279` の全hunkの修正前行と照合した上でそのまま適用（整形・末尾comma・match armのblock化のみ）。テスト条件、期待値、テスト番号、既存Adapter実装、製品コードは変更しない。整形後再CIの確認は未実施。

coverage jobは9 REDにより計測ステップで停止し、report生成・upload未実施。全体100%未達とbranch未計測を維持。整形後CIでfmt/Clippyと同じRED・既存407件PASSを確認し、利用者承認後にexample Adapterを実装する。IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証は未完了、develop未マージ。

#### 5.2.6 整形後の先行RED再確認・検証用Adapter実装（2027-01-02）

整形後の基準コミット `23b8cef024a6a842bf8d2aa7a09faef2ca86bb1d` の [Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53245720550) と [Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53245720518) の実ジョブログを確認した。

| 環境（job ID） | 既存テスト | PROBE-UT PASS | PROBE-UT RED |
|---|---:|---:|---:|
| Windows (164891149759) | 407/407 | 5/14 | 9/14 |
| Linux (164891149772) | 407/407 | 5/14 | 9/14 |
| macOS (164891149860) | 407/407 | 5/14 | 9/14 |
| coverage (164891149288) | 407/407 | 5/14 | 9/14 |

fmt (164891149529)・Clippy (164891149807) はPASS。全4ログでRED 109 subcase IDの集合が一致し、前回のテスト番号・不合格内訳と同じ結果となった（24 PASS/109 RED、計133条件）。既存テスト・fixture構築・状態/バイト比較・コンパイルの失敗なし。coverage reportはREDにより未生成。全体100%未達・branch未計測を維持する。

利用者承認を受け、§5.2.1・§5.2.3に沿って検証用exampleの実装を行った。

- `examples/verify_save_recovery.rs` のprivate module `verify_save_recovery/open_decision_probe.rs` に、既存serde/tomlによる型付きstrict schema、kind固有の属性検証、公開enumへの変換、読取・エラー処理を実装。TOMLの型エラーで原因の属性を特定しやすくするため、各軸の型付き入力とkindに応じた必須・禁止属性の検証を分離した。caseとreasonの文字列は変換しない。両軸の検証を毎回行う。
- 既存inspect/checkのpayload検査・元ログを維持し、それぞれの正常固定返却値のみprivate module経由の実際の判定に置換。プロフィール不存在のみ従来の正常判定。その他の読取失敗は元io kind保持、解析・スキーマ異常はInvalidDataとし、パスと原因を含める。
- 有効プロフィール時の `SR-UI-03 INSPECT_PROFILE`／`CHECK_PROFILE` にcase・候補Root・返却する公開enumのDebug値（reason・flagsを含む）を記録する。検査は読取専用で、キャッシュ、実変換・実復旧、状態/ファイル書込、Event発行を追加しない。
- 先行テスト条件・番号、既存Open/Save等、製品コード、公開API、Cargo.toml、Localization、CI設定、IT-01の旧実機証跡は変更しない。

実装後のRustコンパイル、fmt/Clippy、単体テストGREEN、coverage計測は未確認（作業環境にRust toolchainなし）。次工程は全421テストおよび133 subcaseの合格、追加example処理のカバレッジの確認（不足は別番号で補完）とする。IT-02の12実機試行はCI確認後に進む。IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、全体100%要求は未完了。develop未マージ。

#### 5.2.7 検証用Adapter実装後のGREEN・カバレッジ確認（2027-01-02）

対象コミット `b3eb193873358ff95dd1116b35a207d742f4c0ab` の [Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53248465664) と [Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53248465653)（全job成功）を確認し、実ジョブログの全test resultとOPEN-UI-PROBE-UT-01〜14を照合した。

| 環境（job ID） | 既存テスト | PROBE-UT | 合計 |
|---|---:|---:|---:|
| Windows (164899964056) | 407/407 | 14/14 | 421/421 |
| Linux (164899964068) | 407/407 | 14/14 | 421/421 |
| macOS (164899964101) | 407/407 | 14/14 | 421/421 |
| coverage (164899963785) | 407/407 | 14/14 | 421/421 |

fmt (164899964091) とClippy (164899963854) PASS。全4ログで失敗・ignoredは0、全14番号の実行と成功を確認。先行REDの109条件を含む133条件は各番号の全subcaseを実行し失敗を集約するテスト実装の合格からPASSと判定する（成功時の標準出力は通常のcargo testにより省略されるため、133個の個別PASSログを直接採取したわけではない）。

coverage jobはrustc 1.101.0、LLVM 23.1.8、cargo-llvm-cov 0.9.4。 `cargo llvm-cov --all-targets --all-features --no-report` がexampleの14テストも実行した。通常のreport結果は以下のとおり。

| 指標 | 実行/全数 | カバレッジ |
|---|---:|---:|
| Regions | 5987/11388 | 52.57% |
| Functions | 697/1205 | 57.84% |
| Lines | 6648/11986 | 55.46% |
| Branches | 0/0 | 未計測 |

JSONのartifact `open-commit-coverage`（18445995739）は生成・upload成功。通常のreportのファイル別行に `examples/verify_save_recovery.rs` および `examples/verify_save_recovery/open_decision_probe.rs` が存在しない。exampleの実行とcoverage集計対象を区別する。現行工具の [v0.9.4 README（Exclude file from coverage）](https://github.com/taiki-e/cargo-llvm-cov/blob/v0.9.4/README.md#exclude-file-from-coverage) は既定でexamplesディレクトリを除外し、`--include-examples` で除外解除できると明記。したがって上の数値を追加実装のcoverageとはみなさない。追加処理の関数・行・region coverageは未計測、分岐も未計測であり100%合格は未確定。

**次工程案（承認待ち）**：

- A案（推奨）：既存のcoverage workflowの計測と従来reportを維持し、同じ計測データから `cargo llvm-cov report --include-examples --show-missing-lines` と `cargo llvm-cov report --include-examples --json --output-path coverage-with-examples.json` の別reportを出力・保全する。該当moduleのファイル別関数・行・regionの分母と未実行箇所を確認し、example本体の既存GUI処理全体のcoverageとは区別する。分岐は既存stable計測と混同せず、実際の計測可否・方法を別途確定する（工具の `--branch` はunstable）。不足が判明した場合は追加の番号付きテストを設計・承認してから配置する。
- B案：既存workflowは変更せず、別の隔離Windows検証環境でexample明示実行と `--include-examples` を使用した追加計測を行う。旧IT-01のsource、target、exe、比較基準・証跡を上書きしない。

この時点では製品コード、example、テスト、CI設定を変更しない。OPEN-UI-IT-02の実機12試行にはまだ移行しない。全体100%未達・branch未計測、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、develop未マージを維持する。

#### 5.2.8 A案承認・exampleを含む別coverage reportの追加（2027-01-02）

利用者承認に基づき、§5.2.7のA案を採用（B案不採用）。基準PR #8 HEAD `3881b21d8ac9117834fd0a7021e04a555dce53ca`。既存の一時的なPR検証用 `.github/workflows/open-commit-coverage.yml` に限り、以下を追加する。製品コード・example・既存テスト、計測コマンド、従来reportの生成/表示/JSON upload、既存Step 1 workflowは不変。

- 既存 `cargo llvm-cov --all-targets --all-features --no-report` の同一計測データから `cargo llvm-cov report --include-examples --show-missing-lines` を実行し、実ジョブログに出力するとともに `coverage-with-examples.txt` に保存する（明示的なbash shellによりパイプで前段の失敗を隠さない）。
- `cargo llvm-cov report --include-examples --json --output-path coverage-with-examples.json` を実行。追加artifact `open-commit-coverage-with-examples` にテキストとJSONを保存する。従来artifact `open-commit-coverage`、`coverage.json` と区別し、従来upload後に追加reportを生成する。テストを別途再実行しない。
- 工具の[公式README v0.9.4](https://github.com/taiki-e/cargo-llvm-cov/blob/v0.9.4/README.md#exclude-file-from-coverage) に従い、examplesの既定除外のみ解除する。追加module `examples/verify_save_recovery/open_decision_probe.rs` のファイル別実行数・分母（関数/行/region）と未実行箇所を評価し、example本体の既存GUI処理・全example合算・従来製品reportの数値とは区別する。branch/MC/DCは今回のstable計測で未計測のまま。

| 検証番号 | 合格・確認条件 |
|---|---|
| OPEN-UI-PROBE-COV-01 | 同一HEADのCIで既存407＋新規14テスト全PASS、従来のreportと従来artifact生成成功 |
| OPEN-UI-PROBE-COV-02 | example追加reportの生成・独立artifact uploadに成功。対象の `open_decision_probe.rs` とexample本体がファイル別reportに存在し、両者を混同せず分母と未実行行を得られる |
| OPEN-UI-PROBE-COV-03 | 対象moduleの関数・行・regionについてカバレッジを判定する。各100%なら計測済み指標のみ合格とし、不足があれば未網羅箇所を別番号付き補完テストの検討対象として記録する。未計測branch/MC/DCと製品全体100%未達を合格扱いしない |

今回はworkflow追加とその記録まで。追加reportおよび上の検証番号の実行結果は新HEADのCI待ち。恒久CI方針の変更、製品・テスト変更、developへのマージ、実機試行なし。IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証、全体100%要求は未完了。

#### 5.2.9 example追加coverage計測結果（2027-01-02）

対象コミット `dd2864083565d7c0b04d07e179415928827af893` の [Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53250258713) と [Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53250258715) の全job成功を確認。実ジョブログ4件（coverage 164905664845、Windows 164905664379、Linux 164905664361、macOS 164905664338）を照合し、各421/421（既存407、新規PROBE-UT-01〜14すべてPASS、失敗・ignored 0）、fmt (164905664462)・Clippy (164905664133) PASS。従来reportと追加reportは単一のcoverage計測から生成、別artifactのuploadに成功した。

| Artifact | ID | 内容 |
|---|---:|---|
| open-commit-coverage | 18446287172 | coverage.json |
| open-commit-coverage-with-examples | 18446925538 | coverage-with-examples.txt、coverage-with-examples.json |

rustc 1.101.0、LLVM 23.1.8、cargo-llvm-cov 0.9.4。追加reportの実ジョブログ上のファイル別集計を確認した（artifact内部JSONの個別レコードを再解析したものではない）。

| 対象 | Regions | Functions | Lines | Branches |
|---|---:|---:|---:|---|
| **examples/verify_save_recovery/open_decision_probe.rs**（追加module） | **130/130 (100%)** | **11/11 (100%)** | **91/91 (100%)** | 未計測 (0/0) |
| examples/verify_save_recovery.rs（既存example本体） | 80/273 (29.30%) | 7/21 (33.33%) | 90/267 (33.71%) | 未計測 (0/0) |
| 従来report合計 | 5987/11388 (52.57%) | 697/1205 (57.84%) | 6648/11986 (55.46%) | 未計測 (0/0) |
| example込みreport合計 | 6197/12752 (48.60%) | 715/1294 (55.26%) | 6829/13323 (51.26%) | 未計測 (0/0) |

追加moduleの未実行region・関数・行は各0であり、missing lines一覧にも当該ファイルは出現しない。example本体の既存未実行行は177行あるが、現行ソースと一覧を照合し、今回追加したinspect/check委譲行（122、132）は未実行行に含まれないことを確認した。既存GUI・初期化処理の未計測/未網羅と新規moduleを区別する。従来report合計値は§5.2.7と一致しており、examplesを含むreport合計値との差は集計対象の違いによる。

| 検証番号 | 判定 |
|---|---|
| OPEN-UI-PROBE-COV-01 | PASS（421件・従来report/独立artifact） |
| OPEN-UI-PROBE-COV-02 | PASS（追加report・別artifact・両対象のファイル別集計） |
| OPEN-UI-PROBE-COV-03 | 合格：Regions/Functions/Linesの3指標。Branches/MC/DCは未計測、全体100%判定は保留 |

**次工程案（承認待ち）**：既存stable CIおよび上の2種類のreportを維持したまま、追加の隔離CI jobでnightly toolchainを使い、`verify_save_recovery` exampleのテスト14番号を明示対象としてbranch coverageを計測する。cargo-llvm-cov [v0.9.4 README](https://github.com/taiki-e/cargo-llvm-cov/blob/v0.9.4/README.md) ではbranch計測をnightlyが必要なunstable機能と明記している。実際のコマンド、toolchainのバージョン、対象ファイルの分母・未実行branch、report/独立artifactを記録し、0/0は未計測と扱う。不足が判明した場合は新規の番号付き補完テストの設計・承認を先行する。MC/DCはbranchとは異なる指標であり、達成を主張しない。今回の結果のみでは全体100%要件を満たさない。IT-02実機12試行にはまだ移行しない。

今回はドキュメントのみ更新。製品コード、example、既存テスト、CI設定およびdevelopを変更しない。IT-01 3/3 PASS、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証未完了。

#### 5.2.10 分岐計測方針承認・nightly隔離CI job配置（2027-01-02）

利用者承認に基づき、§5.2.9の分岐計測案を採用。基準PR #8 HEAD `ccbb99d2fc380768cfb2754d7705d622bf7e980e`。従来stableの `.github/workflows/open-commit-coverage.yml` の `coverage` jobおよび両report・artifactを変更せず、同workflowに独立のLinux job `probe_branch_coverage` を追加する。従来と同じPRブランチ条件・Linux依存を使用するが、checkoutはPR head SHA（手動実行ではgithub.sha）を明示して対象ソースを固定し、nightly toolchain・llvm-tools-previewは別runnerで導入する。cargo-llvm-cov 0.9.4を明示指定し、最新nightlyの実際のrustc/Cargo/LLVMバージョン・コミットとCargo.lockのSHA-256をログ・テキストに記録する（nightlyの日付は初回計測で確定、stableの計測とは区別する）。

- 計測コマンド：`cargo +nightly llvm-cov --example verify_save_recovery --all-features --locked --branch --no-report -- --nocapture`。先行配置済みOPEN-UI-PROBE-UT-01〜14の実行のみを指定し、nocaptureで133条件の個別結果も確認できるようにする。既存all-targetsの421件の実行は従来stable jobで継続。
- 同じnightly計測データから `cargo +nightly llvm-cov report --branch --include-examples` を使用し、missing lines付き集計、JSON、実行回数付き詳細テキスト（`--text`）を出力する。工具の [v0.9.4 README](https://github.com/taiki-e/cargo-llvm-cov/blob/v0.9.4/README.md) および [report実装](https://github.com/taiki-e/cargo-llvm-cov/blob/v0.9.4/src/report.rs) でnightly要件・example除外解除・text reportに `-show-branches=count` が使用されることを確認した。
- 独立artifact `open-decision-probe-branch-coverage`（`coverage-branch-toolchain.txt`、`coverage-branch-summary.txt`、`coverage-branch.json`、`coverage-branch-detail.txt`）へ保存する。対象新規moduleの分岐総数・実行済数・未網羅箇所を特定し、従来stable report合計やexample全体とは区別する。

| 検証番号 | 確認条件 |
|---|---|
| OPEN-UI-PROBE-COV-04 | 独立nightly jobが実際のtoolchainと対象HEAD/Cargo.lockを記録し、PROBE-UT-01〜14、全133条件を実行して合格。従来stable計測・回帰テストにも変更なし |
| OPEN-UI-PROBE-COV-05 | 対象moduleのbranch分母・実行回数が取得できること、summary/JSON/詳細テキストの独立artifact生成。0/0や対象不在、工具・コンパイルエラーは未計測または計測失敗とし、合格としない |
| OPEN-UI-PROBE-COV-06 | 対象moduleのbranch未網羅数0で100%なら分岐指標合格。不足があれば具体的な未網羅箇所を特定し、新規番号付き補完テストの設計・承認を先行 |

`--branch` はunstableであるため、現段階では工具の実動作・分岐数・合否を未確認とする。MC/DCは独立指標で今回計測しない。既存stableの追加moduleのRegions/Functions/Lines各100%達成は維持するが、製品全体の100%要求は未達。今回はCI設定・記録のみ変更し、製品・example・テスト・公開API・依存・旧証跡を変更しない。実機IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証は未完了、develop未マージ。

#### 5.2.11 nightly初回CI結果・Cargo.lock事前生成案（2027-01-02）

対象コミット `3c30b9c3ad445efb4122a734be024ea56f8fe709` の [Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53251399971) は全job成功。[Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53251400025) はstable `coverage` job成功、独立 `probe_branch_coverage` job失敗。

| 環境（job ID） | 結果 |
|---|---|
| Windows (164909297631) | 421/421 PASS、PROBE-UT 14/14 |
| Linux (164909297804) | 421/421 PASS、PROBE-UT 14/14 |
| macOS (164909297893) | 421/421 PASS、PROBE-UT 14/14 |
| stable coverage (164909298010) | 421/421 PASS、PROBE-UT 14/14 |
| fmt (164909297784)・Clippy (164909297403) | PASS |
| nightly probe_branch_coverage (164909297592) | 環境記録step FAIL、計測未実施 |

stableの各4ログで失敗・ignored 0、既存2 artifact（18446198223・18446572308）のupload成功。追加moduleのRegions 130/130、Functions 11/11、Lines 91/91（各100%）および従来report合計52.57%/57.84%/55.46%は前回と同値。Branches 0/0未計測。

nightly jobのcheckout SHAは上記対象commitに一致。Linux依存、rust-toolchain、cargo-llvm-cov 0.9.4の導入は成功した。rustupログのchannel更新日2027-01-02、rustc 1.103.0-nightly（commit `8fa4b7bfca30a67e44bb3fd5bb0ce33099975313`、commit-date 2027-01-01）、LLVM 23.1.8を確認。計測環境記録の `sha256sum Cargo.lock` が `sha256sum: Cargo.lock: No such file or directory`（exit code 1）で停止したため、同stepの後続version記録、14テスト実行、分岐計測、report、artifactは未実施。テストの期待値不一致、コンパイル失敗、分岐不足ではない。

対象commitの [.gitignore](https://github.com/mayusaki3/workflow-ide-framework/blob/3c30b9c3ad445efb4122a734be024ea56f8fe709/.gitignore) は技術検証用Rust lock filesとして `Cargo.lock` / `**/Cargo.lock` を除外しており、同commitのルートにもCargo.lockは存在しない。初回jobの設計がこの既存方針を見落とし、生成前のファイル存在を前提としたことが原因。

| 検証番号 | 状態 |
|---|---|
| OPEN-UI-PROBE-COV-04 | FAIL（環境記録異常。nightlyでのテスト・133条件は未実行） |
| OPEN-UI-PROBE-COV-05 | 未実施（report/独立artifactなし） |
| OPEN-UI-PROBE-COV-06 | 未判定（分岐分母・実行数未取得） |

**再検証方針案（承認待ち）**：既存のCargo.lock非追跡方針を維持し、nightlyの隔離job内だけで環境記録前に `cargo generate-lockfile` を実行する。初回のchannel日付に基づく `nightly-2027-01-02` の導入を試み、実compiler commit/LLVMを再照合する。生成されたCargo.lockのSHA-256と実ファイルを独立証跡として保存し、計測時は同toolchainの `--locked` を維持する。解決された依存の整合性を保持するが、Git管理されていないため別job/従来stableと同一依存解決であるとは主張しない。Cargo.lockの追跡化、製品依存変更、既存stable job、製品コード・テストの変更は行わない。生成または工具導入が失敗すれば分岐未計測のままで原因を分離する。利用者承認後に環境準備だけ修正し再CIする。

今回はドキュメント記録のみ。MC/DC未計測、全体100%未達、IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、develop未マージ。

#### 5.2.12 Cargo.lock事前生成方針承認・nightly再検証準備（2027-01-02）

利用者承認に基づき、§5.2.11の再検証方針を採用する。基準PR #8 HEAD `de5ea0f0f97d801ac4464feeac8032f28e646baa`。既存 `.gitignore` のCargo.lock非追跡方針、製品の依存定義、stable jobは変更せず、独立 `probe_branch_coverage` jobの環境準備を修正する。

- 初回CIのchannel更新日2027-01-02を基に `dtolnay/rust-toolchain@master` の明示toolchain入力で `nightly-2027-01-02` を指定する（[公式README](https://github.com/dtolnay/rust-toolchain/blob/master/README.md) のdated toolchain指定方法）。cargo-llvm-cov 0.9.4を維持し、以降のCargo/rustcコマンドは全て同一toolchainを指定する。環境記録で初回compiler commit `8fa4b7bfca30a67e44bb3fd5bb0ce33099975313`、LLVM 23.1.8の一致を確認する。一致しない場合に無条件に計測しない。
- `cargo +nightly-2027-01-02 generate-lockfile` を環境記録前に実行し、Cargo.lockが非空であること、SHA-256を記録する。生成済みCargo.lock、`coverage-branch-lock.sha256`、`coverage-branch-toolchain.txt` を計測前に独立artifact `open-decision-probe-branch-environment` へ保存することで後続の計測失敗時も依存解決・toolchain証跡を保持する。
- 従来の14番号・133条件の `--example verify_save_recovery --all-features --locked --branch --no-report -- --nocapture` を維持。計測後 `sha256sum --check coverage-branch-lock.sha256` を実施し、lockの途中変更を検出する。独立branch report artifactにもCargo.lockとchecksumを同梱する。生成時の依存解決は別jobや過去のstable結果と同一とは仮定しない。

| 検証番号 | 再検証条件 |
|---|---|
| OPEN-UI-PROBE-COV-04-R1 | 日付固定toolchain・compiler/LLVM照合、Cargo.lock生成、非空・hash記録、環境artifact upload、`--locked` 14番号133条件実行、計測後hash一致 |
| OPEN-UI-PROBE-COV-05-R1 | 分岐summary/JSON/detailとlock証跡のartifact生成、対象moduleの非ゼロ分母と実行数取得 |
| OPEN-UI-PROBE-COV-06-R1 | 対象moduleの分岐未網羅数確認（0なら計測対象分岐100%）。未計測・環境/工具エラーを合格扱いしない |

変更はnightly jobの環境・証跡準備および文書のみ。新HEADの実行は未確認であり再CI結果で判定する。従来stableの3指標100%達成・全体100%未達、branch/MC/DC未計測を維持。製品コード・example・既存テスト・Cargo.toml・.gitignore・旧証跡・developは変更なし。IT-02〜08、Root異常通知、SAVE-RECOVERY残存検証未完了。

#### 5.2.13 nightly分岐カバレッジ再検証結果（2027-01-02）

対象コミット `4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e` の [Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53257787733) と [Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53257787758) は全job成功。nightly `probe_branch_coverage` job 164929554613の実ログを確認し、前回のlock不存在エラー解消を確認した。

| 環境（job ID） | 結果 |
|---|---|
| Windows (164929555132) | 421/421 PASS、PROBE-UT 14/14 |
| Linux (164929554990) | 421/421 PASS、PROBE-UT 14/14 |
| macOS (164929555099) | 421/421 PASS、PROBE-UT 14/14 |
| stable coverage (164929554977) | 421/421 PASS、PROBE-UT 14/14 |
| fmt (164929554723)・Clippy (164929555085) | PASS |
| nightly probe_branch_coverage (164929554613) | 14/14 PASS、133/133個別条件PASS |

stableの4実行ログについて失敗・ignored 0を確認。nightlyは `--nocapture` の実ログから133個のsubcase IDを抽出し、重複なし・全PASSを確認した。番号別件数は01=1、02=1、03=6、04=6、05=24、06=12、07=8、08=46、09=3、10=10、11=2、12=4、13=6、14=4で§5.2.4の配置数と一致する。nightlyテスト失敗・ignored 0、先行9 REDは解消済み。

**nightly測定環境・証跡**：

- checkout HEADは上記対象commitと一致。toolchain `nightly-2027-01-02`、rustc 1.103.0-nightly（commit `8fa4b7bfca30a67e44bb3fd5bb0ce33099975313`）、LLVM 23.1.8、Cargo 1.103.0-nightly（02e765c49 2026-12-25）、cargo-llvm-cov 0.9.4。compiler/LLVM照合PASS。
- Cargo.lockを生成し非空確認、計測前SHA-256 `86a88062be62fc0008138f78a8abe54c7f64054f9d97374fcb4c7bfd23ab9089` を取得。 `--locked` で計測後の `sha256sum --check` は `Cargo.lock: OK`。
- 計測前環境artifactと計測後branch artifactを独立保存した。実ログ上の生成・upload成功およびAPI上のartifact IDを照合した（ZIP内容の独立再展開・JSON個別レコード再解析ではない）。

| Artifact | ID |
|---|---:|
| open-decision-probe-branch-environment | 18449686650 |
| open-decision-probe-branch-coverage | 18448943246 |
| open-commit-coverage | 18449069974 |
| open-commit-coverage-with-examples | 18449294069 |

**nightlyの対象ファイル別計測結果**（実ジョブログのsummary）：

| 対象 | Regions | Functions | Lines | Branches |
|---|---:|---:|---:|---:|
| **examples/verify_save_recovery/open_decision_probe.rs** | **130/130 (100%)** | **11/11 (100%)** | **91/91 (100%)** | **10/10 (100%)** |
| examples/verify_save_recovery.rs（既存example本体） | 80/273 (29.30%) | 7/21 (33.33%) | 90/267 (33.71%) | 6/6 (100%) |

追加moduleは測定された4指標すべて未網羅0。既存example本体のline/function/region未達は区別する。nightlyは検証exampleのみを実行し、総合集計の母集団はstable全ターゲットとは異なる。LLVMの計測対象分岐10/10はMC/DCや全論理経路・全Frameworkの100%を意味しない。stable全ターゲット従来reportはRegions 52.57%・Functions 57.84%・Lines 55.46%（前回同値）、stable追加module3指標100%を維持。

| 検証番号 | 結果 |
|---|---|
| OPEN-UI-PROBE-COV-04-R1 | PASS（固定toolchain、lock・環境保全、14テスト/133条件、計測後hash一致） |
| OPEN-UI-PROBE-COV-05-R1 | PASS（非ゼロ分岐分母、summary/JSON/detail・独立artifact生成） |
| OPEN-UI-PROBE-COV-06-R1 | PASS（対象新規module Branch 10/10、100%） |

追加検証用Adapterの自動テストと測定可能な4カバレッジ指標は合格。次工程は利用者承認後、§5.2.1〜2に基づくWindows実機OPEN-UI-IT-02の準備（別worktree・target・独立バックアップ、case別12試行の基準・ビルド記録作成）とする。全12試行の画面/操作/Event/保存保全を確認するまではIT-02合格としない。旧IT-01の証跡は変更しない。製品全体100%・MC/DC未達/未計測、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了。今回はドキュメントのみ更新、develop未マージ。

#### 5.2.14 Windows実機 IT-02-00 準備開始（2027-01-02）

利用者承認に基づき、§5.2.1〜2のIT-02の12試行準備へ移行する。実機ビルドの製品・検証example基準はCI合格commit `4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e` に固定する。PR #8 HEAD `7cd9c4fa2ffa594f9f604f336d23826850b62bc2` は同commitからテスト仕様とWorkLogだけの更新であり、製品・exampleに差分なしとGitHub compareで確認した。今回のCIで測定可能な新規Adapterの4指標100%、全体100%未達、MC/DC未計測を維持する。

| 準備番号 | 対象 | 確認条件 |
|---|---|---|
| OPEN-UI-IT-02-00-A | 旧証跡・基準確認 | 旧SR-UI-03-EXITのA/Bと基準CSV8件、IT-01の正常A/Bコピー、IT-01全projectの現況19ファイル、旧HEAD・exe・Cargo.lockの一致を確認し、新規日時付きIT02 rootにmanifest・ログを保全。既存データは読取のみ |
| OPEN-UI-IT-02-00-B | 独立ビルド | Aで確定したrootにsource/target/appdataを分離、CI合格commitでdetached worktree、Windows toolchain・exe・新規Cargo.lockのSHA-256とbuild成功を記録。旧lockを流用しない |
| OPEN-UI-IT-02-00-C | 12ケース独立fixture | 旧正常A/Bから独立コピー、Bのケース別コピー12件。全ファイルの注入前/後manifestを別保存、プロフィール以外の差異なし。旧証跡の再照合 |
 
準備はA→B→Cの順で、各結果を確認後に進む。Aは `D:\WORKPLACE\M1SH\DEV\Backups\workflow-ide-framework\SR-UI-03-EXIT` のProject-A/Bとbaseline-A/B.csv、`D:\WORKPLACE\M1SH\DEV\Backups\workflow-ide-framework\OPEN-UI\IT01-20270102-021252597` のsource/target/projectsを参照する。新規rootは同OPEN-UI配下 `IT02-<yyyyMMdd-HHmmssfff>` とし、旧A/Bの基準CSVには相対パスまたは同Projectの正規パスとSHA-256が一意に対応することを要求する。既存CSVの実際の列名はWindows実機で確認し、対応不明・重複・差異・欠落・実行中example・既存rootとの衝突は停止条件（改変・再基準化で解消しない）。既存IT-01のexe/lockは§7.8の固定hashと比較。故障注入済みR01〜03を新たな正常元として利用しない。旧証跡・Project、main/develop作業ツリーへ書き込まない。Aで用意する新rootのmanifest（元A/B・IT-01 projects）を後続B/Cおよび試行前後の比較に利用する。AはGUI起動、ビルド、Projectコピー、fault profile注入をまだ行わない。

新規実機準備・全12試行は未実施。ユーザー実機のAのログ（多重実行時は新日時root、上書き禁止）を受領後にBへ移行する。今回は文書と実機実施手順の提示まで。製品・example・既存テスト、CI設定、develop、旧実機証跡変更なし。IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了。

#### 5.2.15 IT-02-00-A合格・独立ビルド準備（2027-01-02）

利用者提示の preparation-A.log を確認し、OPEN-UI-IT-02-00-AをPASSと判定する。検証rootは D:\WORKPLACE\M1SH\DEV\Backups\workflow-ide-framework\OPEN-UI\IT02-20270102-155635366。実機基準はCI合格commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e。PR #8 HEAD 02bea62780ac5217aa866991dc44a81f34d3873a はこのcommitから文書2件のみの差分（GitHub compare）。

- Git 2.51.0.windows.1、rustc 1.95.0（59807616e1fa2540724bfbac14d7976d7e4a3860、host x86_64-pc-windows-msvc、LLVM 22.1.2）、cargo 1.95.0（f2d3ce0bd）。
- IT-01 HEAD 2d2242a06846dbc198cf01dbbeb12184dea587bc、実行ファイルSHA-256 0A1C5BB3325492FA88C02D3771688CF420FB7631B06F4235DC8619BBF51FC2DA、Cargo.lock SHA-256 5706895CDFE367D42E3E6D43E159757E6F73B7C52BA4781467DC9B2CA4B2159C を照合し、一致。
- 元SR-UI-03-EXITのProject-A/B各4ファイル（計8）を旧baseline-A/B.csv（Algorithm,Hash,Path）と照合し、IT-01正常A/Bの各4ファイルとも一致。IT-01 projects全5件19ファイルの現況inventoryを採取した。故障注入済みR01は3ファイル、R02/R03は各4ファイル。R02設定SHA-256は80097F455164611667E523D478561808FA58F33AD0923B69C3CCDA6414A85ACD、R03設定は11329FD16F752B5929F939A65A8DD641F62B964429AF2F82F60F05DD599841D1。R03の値は今回採取した現況基準である。新rootのbaseline/original-A.csv、baseline/original-B.csv、baseline/IT01-projects.csv（RelativePath,Length,SHA256）を以後の比較に利用する。
- BではAのPASSと旧基準を事前照合し、固定commitから新rootのsource（detached worktree）、target、appdata/Roaming・Localを分離する。旧sourceのGit object storeはfetch/worktree管理情報のみ共有し、旧作業ファイル・旧target・旧lockを変更しない。新sourceでCargo.lockを生成（旧lockを流用しない）、cargo build --locked --example verify_save_recovery --target-dir <新target> を実行する。使用toolchain、HEAD、lockのビルド前後のSHA-256一致、exeのSHA-256、追跡ファイル不変、旧基準再照合を確認し、preparation-B.log、build-head.txt、build-manifest.csvを新rootに保存する。衝突・不一致・ビルド失敗では停止し、既存証跡を上書きしない。
- Aは合格。B実行結果、C、IT-02全12試行は未取得。GUI起動・profile注入はBでは行わない。IT-01は3/3 PASS維持。製品全体coverage100%未達・MC/DC未計測、IT-03〜08・Root異常通知・SAVE-RECOVERY残存検証は未完了。今回は文書更新とB手順提示のみ、製品・example・テスト・CI設定変更なし、develop未マージ。

#### 5.2.16 IT-02-00-B合格・独立fixture準備（2027-01-02）

利用者提示の preparation-B.log でOPEN-UI-IT-02-00-BをPASSと判定する。§5.2.15の検証root・固定commitを維持。独立sourceのdetached HEAD 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e・作業ツリーclean、rustc/cargo 1.95.0、host x86_64-pc-windows-msvc、LLVM 22.1.2を確認。新規lock生成（470 packages）、cargo build --locked --example verify_save_recovery（dev profile、1m26s）成功、Cargo.lockのビルド前後SHA-256一致、build-head.txtとbuild-manifest.csvの保全を確認した。

| 相対パス | サイズ（byte） | SHA-256 |
|---|---:|---|
| source/Cargo.lock | 121691 | C7B163D3FA30928CA96A2D45104A1A5691E25B9A9AC6B357549C8A9D915BE549 |
| target/debug/examples/verify_save_recovery.exe | 48855040 | 63309D0D1174E8FF8C60F30EE893A0BF00059C747CD74D73A325AC99995F5888 |

旧SR-UI-03-EXIT元A/B 8ファイル、IT-01 projects 19ファイル（計27）ならびに旧HEAD・exe・lockの全比較がビルド前後で一致。旧検証環境の保全を確認した。次のCでは上記新ビルドおよび旧基準を事前/事後に再照合する。

- C-01：A/Bの合格ログ、固定HEAD、build-manifest、旧baseline、検証example非実行を確認。出力先衝突時は停止。
- C-02：新rootのprojectsに元の正常A/BをそれぞれProject-A/Project-Bとしてコピー、別途Bの独立コピーProject-B-R01〜R12を作成する（計14件、注入前56ファイル）。project.toml内のmetadata名・Root相当の実データ・既存保存情報は編集しない。元A/Bの採取済み基準と全コピーの内容一致を確認し、baseline/IT02-projects-before.csvを保全。
- C-03：§5.2.2・固定commitのOPEN-UI-PROBE-UT-06に一致する12プロフィールを対応するBのapplication/open_decision_probe.tomlへ追加。caseはOPEN-UI-IT-02-01〜12。reasonありの値は互換性「IT-02: compatibility reason」、整合性「IT-02: consistency reason」、なしはキーを省略する。異常kindのhandled=false、Inconsistentのcan_recover=true、can_openは表の条件どおり。正常kindに異常属性を追加しない。UTF-8 BOMなし・LFでUT-06と同じTOML文字列を用い、各プロフィールの事前算出SHA-256と書込結果を照合する。
- C-04：全14コピーの既存56ファイル不変、12プロフィール追加のみ、合計68ファイルを確認。baseline/IT02-projects-after.csv及びbaseline/IT02-case-profiles.csvを保全。C-05：新ビルド・旧証跡の再照合、preparation-C.logに結果を記録。CではGUI起動・Open・Saveを行わない。既存Project/証跡を上書きまたは削除しない。
- C手順のプロフィール12件は別のTOML解析器でも構文を照合した。Windows PowerShell手順の実行とCの合否は利用者ログ待ち。A/B合格、C/全12実機試行は未完了。IT-01 3/3 PASS、IT-03〜08・Root異常通知・SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

#### 5.2.17 IT-02-00-C合格・R01実機試行準備（2027-01-02）

利用者提示の preparation-C.log を確認し、OPEN-UI-IT-02-00-CをPASSと判定する。検証root IT02-20270102-155635366、固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、§5.2.16のexe/lock SHA-256を維持。

- C-01〜05全PASS。独立Project-A/BとProject-B-R01〜12（14件）を作成、注入前56ファイルは元A/Bのmanifestと一致。C-03の12プロフィールは§5.2.2および固定commitのPROBE-UT-06とcase、kind、reasonの有無と原文、handled、can_open、can_recoverが一致し、書込後に事前算出長・SHA-256の照合を通過した。
- C-04で既存56ファイル保持、プロフィール12追加のみ、全68ファイル一致。baseline/IT02-projects-before.csv、IT02-projects-after.csv、IT02-case-profiles.csvを後続比較基準として保全した。C-05で元A/B 8・IT-01 projects 19の旧27ファイル、旧/新HEAD・exe・Cargo.lock、新build manifest再照合PASS。A/B/C 3/3準備PASS。実画面12試行の合格を意味しない。
- 次はOPEN-UI-IT-02-01（R01）。独立processでProject-Aを先に通常Openし、タイトル、Payload saved-A、Open success/attempt 1/1、Fail Open OFF、Registry、resources panelを確認してからProject-B-R01を選ぶ。Application data Converted（handled=false、reason=IT-02: compatibility reason）とConsistentを実AdapterのINSPECT_PROFILE/CHECK_PROFILEで照合する。日本語の定型理由は「Application dataの変換が報告されました。」、原文reasonを通常表示。候補metadata名Project-B・Root全文、続行有効・キャンセル、既定値使用説明・技術詳細・Open不可説明・復旧操作がないことを確認する。
- R01は続行を押さずキャンセルし、Aの状態・Registry・Panel維持を確認して通常終了。Aの判断前、候補判断画面、取消後を画面証跡とし、AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、候補のINSPECT/CHECKと両PROFILEログ、候補未確定、Application CloseRequested→Project CloseRequested(A)→Closed→Application Closing、ExitCode 0を確認する。旧27ファイル・IT-02全68ファイル・固定ビルドを試行前後で再照合する。
- R01専用証跡root R01（衝突時は停止）にverification.log、stdout.log、stderr.logを保存し、画面は利用者から提示を受ける。APPDATA/LOCALAPPDATAはIT02のappdata/R01に分離して子processへ渡し、親processの環境変数は復元する。作業ディレクトリはR01。GUI操作と自動照合を区別し、画面・利用者実操作確認までR01全体を合格としない。
- 今回は準備結果のドキュメント記録とR01実施手順提示のみ。WindowsのR01実行・全IT-02試行未取得。IT-01 3/3 PASS、IT-03〜08・Root異常通知・SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

#### 5.2.18 IT-02-R01初回結果・終了コード取得の再検証（2027-01-02）

利用者提示の R01/verification.log およびスクリーンショット3枚（2027-01-02 164537.webp、164605.webp、164643.webp）を照合した。IT02-20270102-155635366、固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e を維持。

- R01の日本語暗色Theme実画面で、現行Project-A、saved-A、1/1、Fail Open OFF、Registry resource-18f5719eb06825e4-1とresources/registered.txtが判断前・判断中・取消後とも維持された。候補名Project-B・Root全文・「Application dataの変換が報告されました。」・原文 IT-02: compatibility reason・続行/キャンセルを確認。Framework異常理由、既定値使用説明、技術詳細欄、Open不可説明、復旧操作は表示なし。取消後に判断画面が閉じ、候補未確定。
- 候補Rootに対するINSPECT_PROFILEはConverted { reason: Some("IT-02: compatibility reason"), handled: false }、CHECK_PROFILEはConsistent、各1回。OPEN_ATTEMPT/OPEN_SUCCESS/Opened各1（Aのみ）、SAVE/OPEN_FAILED 0。AのRegistry参照照合true、Panel要求を確認。Application Starting→Started→Project Opened(A)→Application CloseRequested→Project CloseRequested(A、saved-A、1/1)→Project Closed→Application Closingを確認。
- 試行前後の旧27＋IT-02の68ファイル（計95）、両ビルドのHEAD・exe/lock SHA-256比較PASS。製品表示・状態・Event・ファイル保全の観測条件は合格。
- 初回のExitCode欄は空欄で、末尾の自動判定が R01 automated verification failed. で停止した。提示スクリプトの Start-Process -PassThru で返されたProcessからWaitForExit後に終了コードを取得する経路では値を取得できなかった。実際のプロセス終了コードは未観測であり、製品異常終了と断定しない。初回R01は終了コード条件未判定のため全体保留（合格数0/12）。初回ログ・画面は保存、上書き・削除しない。
- 再試行R01-R1-<日時>は同じfixture・固定exe/lockを使用し、別証跡/APPDATAに分離。System.Diagnostics.Process をProcessStartInfoから直接生成・Startし、Process handleを保持、stdout/stderrを別ファイルへ非同期コピー、WaitForExit後のExitCodeを明示取得する。GUI前に同一捕捉処理でcmdの終了コード0/7を照合し、取得不成立ならGUIを起動しない。再試行でA→B-R01判断→キャンセル→A維持→通常終了、実Event・前後全95ファイル・ハッシュ一致、ExitCode 0を再確認する。画面は再提示を受け、合格確認後R02へ移行する。
- 今回は初回観測結果と再試行手順の記録のみ。再試行はWindows実機未実施。IT-01 3/3 PASS、IT-02実機0/12（R01保留）、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・自動テスト・CI設定変更なし、develop未マージ。

#### 5.2.19 R01-R1-A終了コード取得自己検証の結果（2027-01-02）

利用者提示の R01-R1-20270102-165842329/verification.log を確認した。直接Process起動によりcmdの実ExitCode 0（PID 75292）、7（PID 76016）の取得・表示は成立したが、呼出側の比較で ExitCode capture self-test failed. により停止した。GUI起動、Project操作、実Applicationの終了コード取得は未実施。R01初回の画面/Event/ファイル保全結果を維持し、R01全体は保留（IT-02実機0/12）。

原因候補はPowerShell関数のsuccess streamへの意図しない出力混入。前回手順ではTaskのGetAwaiter().GetResult()を2回出力抑制せず呼出していたため、実ExitCode以外のオブジェクトが関数戻り値に混入した可能性が高い。ただし実戻り値の件数・型は前回ログから未確認であり、原因確定には診断を要する。

次の R01-R2-A はGUIなしの独立自己検証。前回同様の起動・handle保持・非同期stdout/stderr捕捉で出力抑制なしの戻り値件数/型/値を観測し、抑制あり（2箇所を[void]化）で終了コード0/7がそれぞれInt32 1件だけ返ること、stdout/stderrの内容一致を合格条件とする。日時付き新規証跡に保全、旧R01/R01-R1の結果は上書きしない。GUI再試行は自己検証合格ログ受領後に実施する。製品・example・自動テスト・CI設定変更なし、develop未マージ。

#### 5.2.20 R01-R2-A自己検証合格・R01-R2-B実機再試行（2027-01-02）

利用者提示の R01-R2-A-20270102-180557021/verification.log を確認した。PowerShell 5.1.26100.10248。出力未抑制では実ExitCode 0/7を正しく取得するが、どちらも関数戻り値3件（System.Threading.Tasks.VoidTaskResult×2、System.Int32×1）となる。前回R01-R1-Aの比較停止原因を実証した。2箇所のTask.GetAwaiter().GetResult()を[void]で抑制した後は0/7それぞれSystem.Int32単一値、stdout/stderrの期待内容一致、自己検証PASS。製品の終了異常ではなく検証手順の戻り値混入である。

次のR01-R2-Bは同じ固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、exe/lock/fixtureでR01 GUIを再実施する。A自己検証合格ログを事前確認し、別日時rootと子process専用APPDATA/LOCALAPPDATAを使用。実証済みの直接Process起動・handle保持・stdout/stderr非同期捕捉・両Task結果出力抑制を使用し、戻り値1件・Int32・実ExitCode 0を確認する。§5.2.17〜18の画面条件・A状態維持・候補の両PROFILE・Event回数/順序・旧27＋新68ファイル・両ビルドの前後照合を再実施する。初回R01・R01-R1・R01-R2-Aの証跡は上書きしない。再提示ログと実画面が揃ってからR01全体合格を判定しR02へ進む。

今回R01-R2-AのみPASS。実Applicationの終了コード・再試行画面は未取得、IT-02実機0/12（R01保留）。IT-01 3/3 PASS、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証、全体coverage100%未達・MC/DC未計測は維持。製品・example・テスト・CI設定変更なし、develop未マージ。

#### 5.2.21 R01実機最終合格・R02試行準備（2027-01-02）

利用者提示の R01-R2-B-20270102-194832892/verification.log と画面2枚（2027-01-02 194922.webp、194933.webp）を照合した。固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、IT02-20270102-155635366。

- R01-R2-B-01〜07全合格。自己検証PASS、実Applicationの関数戻り値1件・System.Int32・ExitCode 0を確認。候補の実INSPECT_PROFILE=Converted（reason=Some("IT-02: compatibility reason"), handled=false）、CHECK_PROFILE=Consistent各1、AのOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0。Application CloseRequested→Project CloseRequested(A、saved-A、1/1)→Closed→Application Closing。Lifecycle sequence PASS。
- 日本語暗色Themeの判断画面で候補metadata名Project-B・R01 Root全文・変換定型理由と原文reason・続行有効/キャンセル、不要な理由/詳細/復旧操作なし。取消後Project-A、saved-A、1/1、Fail Open OFF、Registry resource-18f5719eb06825e4-1、resources/registered.txtが維持。Registryログid_lookup_matches=true、Panel要求対象A。初回の判断前画面を含む証跡も保全。
- 旧27＋新68ファイル（95/95）、両HEAD・exe/lock・R01 profile hashが前後一致。初回のExitCode欠落、「R1」の自己検証停止と「R2-A」の修正実証を不採用/補助試行として保全し、R01-R2-Bを採用。OPEN-UI-IT-02-01（R01）最終PASS、IT-02 1/12、R02〜12未実施。
- 次はOPEN-UI-IT-02-02（R02）：Converted { reason: None, handled: false }／Consistent。R02 profile SHA-256 FC4816EF8DA60F1EF72382E67B8D0729431020D518ECEA20D1E078C25F1E276F。変換定型理由のみ、Application追加理由・空欄ラベル・Framework既定値説明・技術詳細・Open不可説明・復旧操作なし、候補名Project-B・Root全文、続行有効/キャンセル。A通常Open→B-R02判断→キャンセル→A維持→終了。実証済みR01-R2-Bの直接Process/単一Int32取得、実Eventと候補profile、旧27＋新68ファイル・固定ビルド前後比較を再利用し、別証跡/子process専用appdataに保存する。R02実機ログ・画面取得後に次へ進む。
- 今回はドキュメント更新とR02手順提示のみ。IT-01 3/3 PASS、IT-02 1/12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

#### 5.2.22 R02実機合格・R03続行不可試行準備（2027-01-02）

利用者提示の R02-20270102-195848951/verification.log と画面2枚（2027-01-02 195925.webp、195936.webp）を照合した。固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、IT02-20270102-155635366。

- R02-A〜H全合格。戻り値1件・System.Int32・ExitCode 0、実INSPECT_PROFILE=Converted { reason: None, handled: false }、CHECK_PROFILE=Consistent各1。AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、終了Lifecycle sequence PASS。Registry id_lookup_matches=true・Panel要求対象A。
- 日本語暗色Themeで候補metadata名Project-B、R02 Root全文、「Application dataの変換が報告されました。」のみ表示。追加reason・空欄ラベル・Framework既定値説明・技術詳細・Open不可説明・復旧操作なし、続行/キャンセルを確認。取消後Project-A・saved-A・1/1・Fail Open OFF・Registry resource-18f5719eb06825e4-1・resources/registered.txt維持。試行前後の旧27＋新68ファイル（95/95）、両HEAD・exe/lock、R02 profile hash一致。OPEN-UI-IT-02-02最終PASS、IT-02 2/12。
- 次はOPEN-UI-IT-02-03（R03）：Incompatible { reason: Some("IT-02: compatibility reason"), handled: false }／Consistent、続行不可。profile SHA-256 76017545D05D7A4E5141B3DC4265C3CE2149EF62A70469448B6F05A8EDA15456。現行Localizationの「Application dataに互換性がありません。」「このProjectを開くことはできません。」、Application reason原文、候補名Project-B/Root全文、続行ボタン無効・キャンセル有効、不要な既定値説明・技術詳細・復旧操作なしを確認。
- A通常Open→B-R03判断→無効の「続行して開く」を実際にクリックし確定されない（判断画面維持、A状態及び1/1維持）ことを確認→キャンセル→A保持→通常終了。クリック実施・反応は画面と利用者確認で記録し、Eventで候補へのOPEN_ATTEMPT/OPEN_SUCCESS/Openedなしを補強する。既存の検証済みProcess捕捉、単一Int32 ExitCode 0、実Adapter結果・Event順序/回数・前後全95ファイル及びビルド比較を維持。別日時証跡・子process専用AppData、旧証跡上書きなし。
- 今回ドキュメント更新・R03手順提示のみ、R03〜12は未実施。IT-01 3/3 PASS、IT-02 2/12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

#### 5.2.23 R03実機合格・R04続行不可試行準備（2027-01-02）

利用者提示の R03-20270102-202706605/verification.log と画面2枚（2027-01-02 202752.webp、202800.webp）及び実操作結果「クリックしたが反応せず、Project-Aが維持された。」を照合した。固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、IT02-20270102-155635366。

- R03-A〜H全合格。戻り値1件・System.Int32・ExitCode 0、候補INSPECT_PROFILE=Incompatible { reason: Some("IT-02: compatibility reason"), handled: false }／CHECK_PROFILE=Consistent、両PROFILE各1。AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、Lifecycle sequence PASS。Registry id_lookup_matches=true・Panel要求対象A。
- 日本語暗色Themeで候補名Project-B・R03 Root全文、「Application dataに互換性がありません。」、Application reason原文、「このProjectを開くことはできません。」、無効の続行／有効の取消を確認。既定値説明・技術詳細・復旧操作なし。利用者の無効ボタンクリック実操作で反応なし・A保持の確認を得た。取消後もProject-A、saved-A、1/1、Fail Open OFF、Registry resource-18f5719eb06825e4-1、resources/registered.txt維持。
- 試行前後の旧27＋新68ファイル（95/95）、両HEAD・exe/lock、R03 profile hash一致。OPEN-UI-IT-02-03最終PASS、IT-02 3/12。
- 次はOPEN-UI-IT-02-04（R04）：Incompatible { reason: None, handled: false }／Consistent、続行不可。R04 profile SHA-256 64C4FB9DD725E2C6E369DFA6347A3C4FD4BC96D225EBC514EC9011E8EF5F042A。R03からApplication追加reasonがなくなること、定型理由・不可説明・続行無効・取消有効、候補metadata名/Root、追加理由・空欄ラベル・既定値説明・技術詳細・復旧操作なしを確認する。A→R04判断→無効続行をクリックし無反応/A維持→取消→A維持→通常終了。実操作報告と画面、実Adapter/Event、単一Int32 ExitCode 0、前後全95ファイル・固定ビルド照合を採取。別日時root・子process専用AppData、旧証跡上書きなし。
- 今回ドキュメント更新・R04手順提示のみ、R04〜12未実施。IT-01 3/3 PASS、IT-02 3/12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

### 5.2.24 R04実機合格・R05不整合続行可試行準備（2027-01-02）

利用者提示の R04-20270102-224337330/verification.log と画面2枚（2027-01-02 224443.webp、224509.webp）を照合した。固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、IT02-20270102-155635366。

- R04-A〜I全合格。戻り値1件・System.Int32・ExitCode 0、候補INSPECT_PROFILE=Incompatible { reason: None, handled: false }／CHECK_PROFILE=Consistent、両PROFILE各1。AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、Lifecycle sequence PASS。Registry id_lookup_matches=true・Panel要求対象A。
- 日本語暗色Themeで候補名Project-B・R04 Root全文、「Application dataに互換性がありません。」「このProjectを開くことはできません。」、続行無効・取消有効を確認。追加reason・不要なラベル・既定値説明・技術詳細・復旧操作なし。無効続行の実クリックで変化なし（R04-I: Disabled Continue manual result: Y）。取消後もProject-A、saved-A、1/1、Fail Open OFF、Registry resource-18f5719eb06825e4-1、resources/registered.txt維持。
- 試行前後旧27＋新68ファイル（95/95）、固定HEAD・両exe/lock・R04 profile照合一致。OPEN-UI-IT-02-04最終PASS、IT-02 4/12。
- 次はOPEN-UI-IT-02-05（R05）：Compatible／Inconsistent { reason: Some("IT-02: consistency reason"), can_open: true, can_recover: true, handled: false }。既存R05 profileをCの保全manifestと照合。候補metadata名Project-B、R05 Root全文、定型理由「Application dataに不整合があります。」とApplication原文reason、続行有効・取消有効を確認する。互換性異常理由、Open不可説明、Framework既定値説明、技術詳細、復旧操作を表示しない（can_recover=trueでも復旧操作を追加しない）。A通常Open→候補判断→続行せず取消→A維持→通常終了。実際の続行はIT-06まで行わない。実Adapter/Event・Lifecycle・単一Int32 ExitCode 0、前後全95ファイル・固定ビルド照合、画面証跡を採取。別日時root・子process専用AppData、旧証跡上書きなし。
- 今回ドキュメント更新・R05手順提示のみ、R05〜12未実施。IT-01 3/3 PASS、IT-02 4/12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

### 5.2.25 R05実機合格・R06不整合続行可（理由なし）試行準備（2027-01-02）

利用者提示の R05-20270102-234029175/verification.log と画面2枚（2027-01-02 234125.webp、234233.webp）を照合した。固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、IT02-20270102-155635366。

- R05-A〜H全合格。戻り値1件・System.Int32・ExitCode 0、候補INSPECT_PROFILE=Compatible／CHECK_PROFILE=Inconsistent { reason: Some("IT-02: consistency reason"), can_open: true, can_recover: true, handled: false }、両PROFILE各1。AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、Lifecycle sequence PASS。Registry id_lookup_matches=true、Panel要求対象A。
- 日本語暗色Themeで候補metadata名Project-B・R05 Root全文、「Application dataに不整合があります。」、Application原文reason、続行有効・取消有効を確認。互換性異常理由、不可説明、Framework既定値説明、技術詳細、復旧操作なし。取消後Project-A、saved-A、1/1、Fail Open OFF、Registry resource-18f5719eb06825e4-1、resources/registered.txt維持。
- 試行前後の旧27＋新68ファイル（95/95）、固定HEAD・両exe/lock・R05 profile（SHA-256 877F06E4D5EC7BB6745E8C368A4C853F5DE63DB3EEB1231A6EC3EC10DC31F149）照合一致。OPEN-UI-IT-02-05最終PASS、IT-02 5/12。
- 次はOPEN-UI-IT-02-06（R06）：Compatible／Inconsistent { reason: None, can_open: true, can_recover: true, handled: false }、続行可。§5.2.2の条件とCで採取したmanifest、UTF-8/LFプロフィールのSHA-256 11C1CF63B7FDA9D0A78D47F807161166C0272BCE0BB66E2E6D313333ECBD937F（151 bytes）を照合する。候補metadata名/Root、定型不整合理由のみ、続行有効・取消有効、理由の空欄ラベル・不可説明・既定値説明・技術詳細・復旧操作なしを確認。A通常Open→R06判断→続行せず取消→A維持→通常終了。実際の続行成功試行はIT-06。実Adapter/Event・Lifecycle・単一Int32 ExitCode 0、前後全95ファイル・固定ビルド、画面を確認。別日時root・子process専用AppData、旧証跡上書きなし。
- 今回ドキュメント更新・R06手順提示のみ、R06〜12未実施。IT-01 3/3 PASS、IT-02 5/12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

### 5.2.26 R06実機合格・R07不整合続行不可試行準備（2027-01-02）

利用者提示の R06-20270102-235112415/verification.log と画面2枚（2027-01-02 235220.webp、235253.webp）を照合した。固定commit 4bb2ea6d2c0c11f5f162dc464fa5a5267b6a3f7e、IT02-20270102-155635366。

- R06-A〜H全合格。戻り値1件・System.Int32・ExitCode 0、候補INSPECT_PROFILE=Compatible／CHECK_PROFILE=Inconsistent { reason: None, can_open: true, can_recover: true, handled: false }、両PROFILE各1。AのみOPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED 0、Lifecycle sequence PASS。Registry id_lookup_matches=true・Panel要求対象A。
- 日本語暗色Themeで候補metadata名Project-B・R06 Root全文、「Application dataに不整合があります。」のみ、続行有効・取消有効を確認。追加reason・空欄ラベル・互換性異常理由・不可説明・既定値説明・技術詳細・復旧操作なし。取消後Project-A、saved-A、1/1、Fail Open OFF、Registry resource-18f5719eb06825e4-1、resources/registered.txt維持。
- 試行前後の旧27＋新68ファイル（95/95）、固定HEAD・両exe/lock・R06 profile（SHA-256 11C1CF63B7FDA9D0A78D47F807161166C0272BCE0BB66E2E6D313333ECBD937F）照合一致。OPEN-UI-IT-02-06最終PASS、IT-02 6/12。
- 次はOPEN-UI-IT-02-07（R07）：Compatible／Inconsistent { reason: Some("IT-02: consistency reason"), can_open: false, can_recover: true, handled: false }、続行不可。§5.2.2とCのmanifest、UTF-8/LFプロフィールのSHA-256 CA45CEEB4E6D3143CB7F24E1B35F254516AB0F6476CFFD157CED007749B5C521（189 bytes）を照合。候補metadata名/Root、不整合定型理由とApplication原文reason、Open不可説明「このProjectを開くことはできません。」、続行無効・取消有効、互換性異常理由・既定値説明・技術詳細・復旧操作なしを確認。A通常Open→R07判断→無効続行を実クリックし無反応・A維持→取消→A維持→通常終了。手動操作結果Y/N、実Adapter/Event・Lifecycle・単一Int32 ExitCode 0、前後全95ファイル・固定ビルド、画面を取得。別日時root・子process専用AppData、旧証跡上書きなし。
- 今回ドキュメント更新・R07手順提示のみ、R07〜12未実施。IT-01 3/3 PASS、IT-02 6/12、IT-03〜08、Root異常通知、SAVE-RECOVERY残存検証未完了、全体coverage100%未達・MC/DC未計測。製品・example・テスト・CI設定変更なし、develop未マージ。

## 6. 要件対応（Traceability）

| 要件 | 単体・headless自動テスト | Windows実機 |
|---|---|---|
| OPEN-UI-REQ-01 | UT-01 | IT-01, IT-05 |
| OPEN-UI-REQ-02 | UT-01〜03 | IT-01, IT-05 |
| OPEN-UI-REQ-03 | UT-04〜12, UT-14 | IT-01〜04 |
| OPEN-UI-REQ-04 | UT-13, UT-14 | IT-02, IT-04〜05 |
| OPEN-UI-REQ-05 | UT-08〜09, UT-13, UT-18 | IT-02, IT-04〜05 |
| OPEN-UI-REQ-06 | UT-10, UT-16 | IT-05 |
| OPEN-UI-REQ-07 | UT-03, UT-14〜15, UT-17〜22 | IT-01〜03, IT-06〜08 |

全番号は本書のOPEN-UI-UT／OPEN-UI-ITを指す。

## 7. 実施・合格条件

1. テストコード作成前に本仕様を承認する。製品コードを変更せず、まず実際のUIに対する自動テストを作成する。検証用module宣言やfixtureのみの変更は製品処理変更と区別する。
2. 修正前のREDでは、新規表示要件に未対応であることによる期待値不一致を確認する。既存仕様を満たす回帰テストがすでにPASSすることは許容する。テストのコンパイル失敗、fixtureの不成立、取得不能をREDの代用にしない。制御可能なパス解決等の内部境界を必要とするケースはテスト設計時に実現方法を確定し、未実施をRED/PASSと数えない。
3. 実装後は新規テスト全条件と既存テストを全件実行し、Windows/Linux/macOSのCI、fmt、clippy、ビルド結果を確認する。既存の `tests/project_open.rs`、`tests/project_open_commit.rs`、APP-EXIT-UT-01〜08の期待を変更しない。既存のSR-UI-03-07の11試行も回帰対象として維持する。
4. 既存計測workflowの `cargo llvm-cov --all-targets --all-features` とJSON／未実行行一覧を参照し、今回変更した製品処理の全関数・実行可能行・条件分岐を確認する。行計測のみで分岐100%と主張しない。未網羅経路は番号付きの実装依存補完テスト（OPEN-UI-COV-xxx）として管理し、外部仕様ケースと区別する。単体テスト全体のカバレッジ100%という従来の条件は維持し、全体未達を別途記録する。計測できない部分は未計測であり、合格に置き換えない。
5. Windows実機で全必須条件を確認し、画面、ファイル比較、Event、Adapter呼出の証拠を保存する。実機未試行や観測不能があれば明示する。新規30番号の必須条件をすべて確認してから本改善の合否を判定する。実機再現不能の操作種別等を未実施として残す場合は、試行の合否と全体の残存範囲を明示し、未実施条件を合格に含めない。
6. 本改善の結果だけでSAVE-RECOVERY全体の合格またはRoot消失時異常通知の解決とは扱わない。既存の実機未観測条件や100%未達、develop未マージ状態をWorkLogで維持する。

### 7.1 自動テストコード配置（2027-01-01）

基準コミット `f80cd7ea515f7f14a53e048ba6c7aa642c5f1f14` のソースに対し、`src/open_decision_ui_tests.rs` にOPEN-UI-UT-01〜22を番号対応で配置する。crate内部のテスト専用moduleから実FrameworkHostの画面・操作・Controller／Adapterの状態を観測する。テスト名は `open_ui_ut_NN_*`。製品処理およびLocalization resourceを変更しない。

- 日英の選択はテスト実行ファイルの分離した子processで行い、process全体のロケールや利用者設定を他のテストへ波及させない。両言語の試行は独立実行して結果を集約する。テスト用Project・利用者設定は子processに専用の一時ディレクトリを割り当て、実機証拠とは別に扱う。
- 表示の検証は実際のegui描画テキスト、操作の検証はボタン位置へのpointer入力を使用する。UT-18〜22の確定・取消では実Controllerが検査した候補を用いる。UT-13は108組合せを個別に実行して失敗した識別番号を集約する。
- UT-03/16の相対Root取得不能はUnixの子processにおけるcwd消失で再現を試みる。Windowsでは同等の条件を移植可能な方法で制御できていないため、この枝条件は未実施のままとする。必要な場合は製品実装に先立ち内部パス解決境界の試験方法を確定する。取得不能通知の厳密な文言は表示設計で未確定のため、現在の自動テストは選択言語で取得不能である旨を含むことを期待する。
- 配置時点ではRust toolchainのない作業環境によりコンパイル・fmt・clippy・RED・カバレッジを確認できていない。22番号の配置数は実行数・合格数ではない。実際の描画・pointer入力およびfixtureが成立するかを次工程で確認し、必要なテスト側修正を製品実装から分離する。Windows実機8番号は未実施。

実行時の対象抽出例（次工程）：

```sh
cargo test --lib open_decision_ui_tests -- --nocapture
```

### 7.2 修正前実行結果（RED、2027-01-01）

対象コミット `6fb2d0260b54ac574c78bc5cc30c6e6094dab962`。GitHub Actions [Step 1 Framework Sample #1392](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53085205431) および [Open commit coverage verification #32](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53085205428) のジョブログを照合した。

| 環境 | ライブラリ／サンプルビルド | 既存ライブラリ単体テスト | 新規PASS | 新規RED |
|---|---|---|---|---|
| Windows | PASS | 84/84 | 2/22 | 20/22 |
| Linux | PASS | 84/84 | 2/22 | 20/22 |
| macOS | PASS | 84/84 | 2/22 | 20/22 |

- 各環境のライブラリテスト合計は106件（86 PASS、20 FAIL）。新規UT-17・UT-18は既存挙動を満たしてPASS。他20番号は候補表示・理由・詳細等が未実装であることによる期待値不一致をログで確認した。
- UT-13は各環境で108組合せを実行、失敗IDの集合が一致（正常1 PASS・判断画面107 RED、内訳は続行可能47・不可60）。失敗した107組合せすべてで定型理由欠落を確認した。
- UT-01〜03は対象表示または絶対Root欠落、UT-04〜12は理由欠落、UT-14〜15は詳細操作なし、UT-16は日英共通理由欠落、UT-19〜20は詳細操作なし、UT-21はR03欠落、UT-22は候補名欠落でそれぞれ停止した。途中停止後の枝条件は検証できていない。UT-02の保存世代、UT-03/16の取得不能等、未到達条件を実施済みと扱わない。
- fmtの失敗（新規テストの整形差分66 hunk）とclippyの失敗（macro呼出直前の未使用doc comment 22件）は表示要件のREDに含めない。CIの実際のrustfmt差分を元ソースと照合して適用し、当該doc commentを通常コメントに変更する。テスト期待値・製品コードは変更しない。修正後CIのfmt・clippy・同じRED再現は別途確認する。
- coverage jobは86 PASS・20 FAILで測定ステップ終了、coverage report生成・upload未実施。後続のintegration test・カバレッジ100%・Windows実機8番号は未検証。製品実装前に必要なREDを確認し、修正後GREENで全条件を検証する。

#### 7.2.1 テストコード整形修正後の再確認

対象コミット `18a90f90df75a724d16f46f0a76a43b12990b6ec`。[Step 1 Framework Sample #1393](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53140703568)、[Open commit coverage verification #33](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53140703508)。fmt job 164557580339、Clippy job 164557580625はともにPASS。Windows（164557580742）、Linux（164557580845）、macOS（164557580632）およびcoverage（164557580024）の全4ジョブログで86 PASS・20 RED、UT-17/18 PASS、他20番号の表示不足によるRED、UT-13の失敗ID107件の完全一致を確認した。先行REDの再現成立。coverageはテスト失敗で測定完了せず、100%条件は維持。後続未到達条件・Windows実機未実施を合格扱いにしない。製品表示の実装へ進行可能だが利用者確認を待つ。

### 7.3 製品実装後の先行CI確認（2027-01-01）

対象コミット `bdc8bdc607d431089f0e8d21f02fcbd857f965bd`。[Step 1 Framework Sample #1395](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53147254762)、[Open commit coverage verification #35](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53147254737) を照合した。

| 環境 | Framework・sampleビルド | OPEN-UI-UT-01〜22 | 全Rustテスト |
|---|---|---|---|
| Windows | PASS | 22/22 PASS | 400/400 PASS |
| Linux | PASS | 22/22 PASS | 400/400 PASS |
| macOS | PASS | 22/22 PASS | 400/400 PASS |

- UT-13は3 OSで108組合せがすべてPASS（正常1・続行可能47・不可60）。UT-03/16の基準ディレクトリ取得不能はUnixのみ検証済み、Windowsでは同条件は未実施。既存テスト・新規テストの期待値を変更していない。
- Clippy PASS、fmtは今回のlib.rsの2 hunkに限りFAIL。CIが出力した整形差分を適用し、修正後のCIで再確認する。表示挙動は変えない。
- coverage jobも400/400 PASS、artifact 18403983675を出力。全体line 55.35%（11963行中5341未実行）、region 52.45%、function 57.77%。lib.rs line 24.19%。計測対象のlib.rsの追加表示関数（1250〜1438）に未実行行の記載なし。ただし分岐未計測、既存の防御経路等の未実行は残るためカバレッジ100%とは判定しない。
- 後続の整形反映CI、変更箇所のcoverage詳細確認、Windowsでの取得不能の制御可能なprivate境界の補完試験、実機8番号は別途確認する。OPEN-UI全体の合格・developへのmergeはまだ行わない。

### 7.4 整形反映後のCI・カバレッジ詳細確認（2027-01-01）

検証対象 `e309905fada3f81cd8ae3148288dc20b30df979a`。[Step 1 Framework Sample #1396](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53147898900)、[Open commit coverage verification #36](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53147898975) の実ジョブログとcoverage artifact（ID 18405316519）のLLVM JSONを照合した。

| 環境 | Framework・sampleビルド | OPEN-UI-UT-01〜22 | 全Rustテスト |
|---|---|---|---|
| Windows (164580221923) | PASS | 22/22 PASS | 400/400 PASS |
| Linux (164580222011) | PASS | 22/22 PASS | 400/400 PASS |
| macOS (164580221931) | PASS | 22/22 PASS | 400/400 PASS |
| coverage (164580221819) | 測定成功 | 22/22 PASS | 400/400 PASS |

各環境でlibrary 106、integration等294、UT-13の全108組合せPASS。fmt (164580221831)、Clippy (164580221592) PASS。両workflowの結論はsuccess。UT-03/16のWindows実環境での相対Root基準取得不能は未実施。

| 測定範囲 | 行（実行/総数） | region（実行/総数） | function（実行/総数） |
|---|---|---|---|
| 全体 | 6625/11966 (55.37%) | 5963/11367 (52.46%) | 695/1203 (57.77%) |
| src/lib.rs | 775/3194 (24.26%) | 791/3146 (25.14%) | 77/302 (25.50%) |

- JSONのfile集約segmentsで、表示用private関数1250〜1438行は計測対象の未実行region-entryなし。別instantiationや全条件分岐の実行まで保証する結果ではない。
- 変更関連範囲では1792行（`handle_project_result` のopen_contextなし）、3350行（続行処理でController/Adapter組が成立しない）、3357行（取消処理でControllerなし）に実行数0のregion-entryが存在する。対応する防御条件は§7.5で個別に扱う。なお通常のOpenでこれらのHost不整合を生成することを仕様とはしない。
- `open_decision_absolute_root` の取得失敗（Windowsを含む再現性のある試験）、結合後の非絶対パス拒否は、行／region実行済みだけでは全条件を確認できない。小さいviewportでの実スクロールと操作到達性、候補切替時のスクロール位置の初期化も補完対象とする。
- JSONのbranchesは総数0、MC/DCも総数0であり、未計測。CIで使われたcargo-llvm-cov 0.9.4の[README](https://github.com/taiki-e/cargo-llvm-cov/blob/v0.9.4/README.md) では `--branch` はunstable、nightlyを必要とする。現行CIを直ちに置き換えず、補完テスト後に別計測工程として対応可否・toolchain固定と計測対象を確認する案とする。現時点で分岐100%とはしない。
- 全体未実行行5341のうち、lib.rs 2419、controller_panel.rs 629、flow_editor.rs 363、theme.rs 217、text_editor.rs 184などが残存。今回の表示改善だけで全体100%には到達しない。共通の単体テスト100%要求は変更せず、module単位で未実行対象・番号付きテスト・到達不能の根拠を別工程で整理する。除外・閾値引下げは行わない。

### 7.5 実装依存補完テスト設計（承認済み）

既存22番号の期待値と公開仕様は変更しない。以下の6番号を追加候補とし、`src/open_decision_ui_tests.rs` の内部テスト（`open_ui_cov_NN_*`）に配置予定。既存private境界、子process、実egui描画、Project/Adapter fixtureを利用する。製品コード・公開API・既存CIは本工程で変更しない。テスト実装と実行は利用者承認後とする。

| テスト番号 | 前提・操作（各条件は識別子付きで独立評価） | 期待結果・観測点 |
|---|---|---|
| OPEN-UI-COV-001 | `open_decision_absolute_root` を直接呼ぶ。A: 絶対Rootと呼出可能回数0のlookup、B: 相対Rootと絶対基準（lookup 1回、存在しない経路・親成分を含む）、C: 相対RootとErr（lookup 1回）、D: 相対Rootと相対基準（lookup 1回）。WindowsのみE: 異なるdriveのdrive-relative pathと絶対基準。 | Aは入力パスそのまま、Bは結合した絶対パス（canonicalizeや存在確認・代替Rootなし）、C/DはNone。Eは結合後も絶対でない場合にNoneとなることを固定入力で確認する。OSのcwdを変更せず全3 OSで失敗注入を実施。 |
| OPEN-UI-COV-002 | 日英隔離processで `open_decision_target` の実描画を実行。A: 相対RootとErr、B: 相対Rootと相対基準。C: 絶対Root＋未呼出lookup、D: 相対Root＋有効な絶対基準。候補名・パスを既存の正規fixtureから用意し、全ケースで表示前後の入力を比較する。 | A/Bは選択言語の取得不能説明と元の相対Root、C/Dはフルパスと候補保存名を表示し取得不能通知なし。未定義key、代替Root、入力値変更、誤ったフルパスなし。日英の定型文はLocalizationの正本と独立期待値で照合する。直接描画境界の検証であり、Windows実機のcwd消失を再現したとは扱わない。UT-03/16維持。 |
| OPEN-UI-COV-003 | `handle_project_result(NeedsOpenDecision(result), None)` を内部から合成入力する。A: 候補なし、B: 既存候補と展開済み詳細あり。1792行の防御経路を確認。 | Aでは新たな候補を生成せず、Bでは既存候補context/result/confirmed_dirtyおよび現在の詳細状態を上書きしない。旧Projectのsession・設定・Registry・Application、Dirty、Event/Adapter呼出、保存ファイル不変。内部防御挙動であり外部の正常Openには要求しない。 |
| OPEN-UI-COV-004 | 続行可能な正規候補を用意し、テスト内だけでA: Controllerを一時的に外す、B: Adapterを一時的に外す（Controllerあり、unsaved通知同期済み）。実dialogへのpointer操作で続行を試みる。 | A: 保持候補をtakeせず、確定なし。B: 現行の防御経路（3350行）で既存コードどおりUI候補・詳細を解除し、Adapter確定・Opened・保存なし（内部Controller候補の破棄までは要求しない）。両条件でpanicなし。取り外した依存を復元して旧Project・Dirty・Event、A/Bのファイルを比較し、fixtureを廃棄する。異常なHost構成の挙動を固定する防御テストであり公開契約の追加や自動復旧設計は行わない。 |
| OPEN-UI-COV-005 | 判断待ち・詳細展開済みでControllerをテスト内だけ一時的に外し、実dialogの取消ボタンを操作（3357行）。 | UI候補と詳細が解除され、panic／Adapter確定／Opened／Saveなし。依存を復元後に旧状態・保存ファイルを比較する。存在しないControllerに対するdiscard完了は主張しない。正常なController付き取消はUT-20で検証済み。 |
| OPEN-UI-COV-006 | 実egui描画を現行1400×1000および小さい640×480 logical pointsのheadless試験条件で実行。日英、長い候補名/Root/非空reason/詳細、複数理由、続行可/不可を評価。実pointerで本文をスクロールし、必要な詳細を展開、取消後に同一または別候補を再検査する。 | 描画shapeのtext/glyph領域とclip rectを照合して全情報にスクロールで到達できること、実操作ボタンがviewport内でクリック可能であること（拒否時は取消有効・続行無効）、候補切替時に折りたたみと実スクロール位置が先頭へ戻ることを確認。スクロール操作中の旧状態・候補・Event・保存ファイルに副作用なし。サイズはheadlessの試験入力でありWindowsの実機最小サイズやTheme・フォントの見え方の保証ではない。IT-05は別途実施。 |

#### 7.5.1 実装・計測の注意

- COV-001/002は既存の `FnOnce` 境界を利用し製品へのtest hook追加は不要。COV-003〜005は正常なHost制御から意図的に逸脱させるテストである。依存を外した間に通常Host lifecycleや副作用を起動しないため、必要なら既存fixtureのテスト側frame処理を分離し、実 `project_dialogs` で操作する。既存テスト期待値は変更しない。
- 3274行でpending_openを確認し、同一描画closureで参照した後、3321行のtakeまで候補を解除する処理がない。通常制御のままではtakeがNoneになる経路および3292行のexpect失敗は到達しないと評価する。到達させるためだけの製品test hookや状態変更はしない。分岐計測結果が出た後に到達性を再確認し、必要な設計判断は別途承認を得る。
- 補完6番号を追加後、3 OS全テスト・fmt・clippyと同じcoverage workflowを再実行し、数値・0 count領域・番号別結果・未実施条件を比較する。行／region測定結果と独立条件検証を混同しない。分岐計測用nightlyについては別途承認後に検証し、計測不能・到達不能・未実施をPASSや除外に置き換えない。
- テストコード・製品コードの変更はまだない。OPEN-UI-COV-001〜006とWindows実機OPEN-UI-IT-01〜08は未実施。Root消失時の異常通知、SAVE-RECOVERY残存検証および全体100%条件も別途維持する。develop未マージ。

### 7.6 補完テストコード配置（2027-01-02）

利用者承認によりPR #8 HEAD `ceef020d38194ab5e68cf3ae6cf6aa7925470007` の§7.5を基準に、`src/open_decision_ui_tests.rs` に6番号を追加した。既存のOPEN-UI-UT-01〜22の処理・期待値、および製品コード・公開API・Localization resource・CI設定は変更しない。

| 番号 | テスト関数 | 実施方法 |
|---|---|---|
| COV-001 | `open_ui_cov_01_absolute_root_boundary` | private lookupの呼出回数・戻り値。A〜D共通、E Windows限定。 |
| COV-002 | `open_ui_cov_02_target_lookup` | 日英の隔離processでA〜Dの実描画を検査。取得不能定型文は日英resourceの正本に基づく独立期待値、lookup回数は描画呼出単位で比較。 |
| COV-003 | `open_ui_cov_03_missing_context` | Contextなしの合成結果で前後状態比較。既存候補なし／あり。 |
| COV-004 | `open_ui_cov_04_continue_missing_dependency` | 正規候補があるfixtureのController／Adapterを一方ずつ外し、直接実dialogを描画してpointer操作。依存を復元して比較。 |
| COV-005 | `open_ui_cov_05_cancel_missing_controller` | 正規候補、詳細展開済みでControllerなしの取消を実施。依存復元後に前後状態を比較。 |
| COV-006 | `open_ui_cov_06_scroll_and_reset` | 日英、2 viewport、続行可／不可の8条件。実Controllerで長い候補名・Root・Application reason・Save IDを検査。実MouseWheel操作で各wrapped rowのglyph meshとclip rectの関係を確認、実pointerで詳細・取消・続行を操作。取消後の同一／別候補再検査時、先頭表示位置を本文clip基準で比較。 |

- COV-003〜005は異常な内部Host構成用のテストで、外部契約の追加や自動復旧処理の変更を行わない。COV-004/005は通常のHost lifecycleを実行せず、直接実 `project_dialogs` を操作する。
- COV-006はeguiのlogical points内の描画検証であり、物理画面、OSウィンドウ制約、Theme、実フォントの視認性評価の代替ではない。COV-001/002はWindowsの実cwd消失を再現したものではない。
- 作業環境でRust toolchainを確認できないため、ローカルコンパイル・fmt・clippy・実行は未実施。配置数6はPASS数ではない。次に既存CIで3 OSのビルド、fmt/clippy、全テストおよびcoverage JSONを確認する。追加テストが現行製品の不具合を示す場合、その証拠を記録し、製品変更は別途設計・承認を得る。

#### 7.6.1 初回CI・診断追加

対象コミット `d0bfa4f2e3f4b3b4a2be898013970e8c131114fd` の [Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53156839554) と [Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53156839585) を確認した。

| 環境 | COV-001〜005 | COV-006 | 全library |
|---|---|---|---|
| Windows (164608247457) | 5/5 PASS | FAIL | 111 PASS / 1 FAIL |
| Linux (164608247701) | 5/5 PASS | FAIL | 111 PASS / 1 FAIL |
| macOS (164608247722) | 5/5 PASS | FAIL | 111 PASS / 1 FAIL |
| coverage (164608247723) | 5/5 PASS | FAIL | 111 PASS / 1 FAIL |

- 全環境の実ログで既存OPEN-UI-UT-01〜22およびCOV-001〜005のPASSを確認。WindowsではCOV-001-Eを含む成功だがWindows実cwd消失は未実施。COV-006は日英両processで初期Cancelの完全可視位置を取得できず、旧テスト2270行のNone unwrapで停止した。後続のviewport・可否条件に到達していないため、製品不具合と断定せず、8条件の個別結果もまだ未確定。
- Clippy (164608248031) PASS。fmt (164608247707) は追加テストの整形差分3 hunkでFAIL。報告差分を元行に照合して反映する。
- COV-006では既存の可視性・全行・実pointer・状態比較の期待値は変更せず、各言語内でviewport×可否条件を独立実行し、失敗を集約するよう修正した。初期本文clip、対象位置、操作ラベルの実glyph bounds、clip、elided状態を診断出力。可視判定を緩めず、始めの失敗で他条件を隠さない。製品コードに変更なし。
- coverage jobはテスト失敗で測定ステップ停止、report出力・artifact uploadなし。本変更後のCI再確認待ち。補完6番号全合格、全体100%、Windows実機8番号の完了を主張しない。

#### 7.6.2 8条件の再CI結果、原因切り分け（2027-01-02）

対象 `ddea803387c79a65e0fdeafb208c247d232af72d`。[Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53157549367)、[Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53157549360)。Windows (164610480668)、Linux (164610480565)、macOS (164610480692)、coverage (164610480314) の実ログは全条件で一致。COV-001〜005および既存UT-01〜22 PASS、library 111 PASS/1 FAIL。Clippy (164610480507) PASS、fmt (164610480549) は2 hunkの整形差分。coverage reportはテスト失敗により未生成。

| Headless viewport | 言語 | 続行可能 | 続行不可 | 停止原因 |
|---|---|---|---|---|
| 1400×1000 | en-US | FAIL | FAIL | 続行・取消、不可時には不可説明の描画shapeなし |
| 1400×1000 | ja-JP | FAIL | FAIL | 同上 |
| 640×480 | en-US | PASS | PASS | なし |
| 640×480 | ja-JP | FAIL | FAIL | R03の短縮期待値と全文galleyの完全一致が成立しない |

- 640×480 ja-JPはテスト側の期待値不一致。設計§4のOPEN-UI-R03と現行 `resources/locales/ja-JP.toml` の正本は「Framework設定のSave IDが一致しません。ProjectとFramework設定の保存識別情報が異なります。」。既存 `Language::reasons()[2]` は部分文字列テスト用の先頭1文で、COV-006のgalley完全一致には不適切だった。COV-006のみ、設計の全文を独立期待値として使用する。製品文言や既存UTの期待値を変更しない。
- 大画面の第4frameで本文clip y=53.7〜569.7（続行可）、53.7〜623.7（不可）で全3 OS・両言語一致。小画面では53.7〜389.7。大画面では当該操作shape自体がないため単なるglyph extentの判定誤差ではない。
- `lib.rs:3277〜3310` はroot viewportの高さから150を引いた上限をScrollAreaへ与えるが、Windowは幅だけ指定している。依存egui 0.34.3の [Window](https://github.com/emilk/egui/blob/0.34.3/crates/egui/src/containers/window.rs#L59-L65) は既定内側高さ420、[Resize](https://github.com/emilk/egui/blob/0.34.3/crates/egui/src/containers/resize.rs#L215-L288) は前frameの内容サイズへ拡張、[ScrollArea](https://github.com/emilk/egui/blob/0.34.3/crates/egui/src/containers/scroll_area.rs#L735-L800) は親の使用可能サイズと上限の小さい方を使用する。大量の内容が先に領域を占有し、後続の固定操作領域がclip外となり、次frameでのみ親が拡張される仮説と実測が整合する。最終的に可視になるか、十分な自動再描画要求があるかは第4frameの証拠だけでは未確定。
- COV-006に最大24 frameの無入力観測を追加し、実viewport、Window外形、本文clip、各操作の可視状態、root.repaint_delayを記録する。第4frameの既存判定を維持し、後から可視になった結果で初期FAILをPASSへ変更しない。大画面の形成過程を切り分けるための診断であり実機時間や描画上限の新仕様ではない。fmtの実差分2 hunkも反映する。
- 製品処理未変更。原因確定後、実際のWindow内利用可能領域に対して固定操作領域を先に確保し残りをスクロール本文とする表示修正案の要否を検討し、利用者の承認を得る。テスト診断の次CIは未確認。

#### 7.6.3 無入力frame観測結果と製品表示修正の要否（2027-01-02）

検証対象 `9c578784e839e60e79987ead426a3289567d2293`。[Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53164302125)・[Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53164302005)。Windows (164631718104)、Linux (164631718000)、macOS (164631717997)、coverage (164631717539) の全jobで以下が一致。fmt (164631718034)、Clippy (164631717773) PASS。各library 111 PASS/1 FAIL、COV-001〜005と既存UT-01〜22 PASS。COV-006だけFAILのため後続integration・coverage reportは未完了。

| Viewport | 日英 | Open | 第4frame | 初めて固定操作領域すべて可視 | 第3frame以降のroot repaint_delay |
|---|---|---|---|---|---|
| 1400×1000 | 共通 | 可 | FAIL | 第17frame | Duration::MAX |
| 1400×1000 | 共通 | 不可 | FAIL | 第11frame | Duration::MAX |
| 640×480 | 共通 | 可 | PASS（全試行） | 第2frame | Duration::MAX |
| 640×480 | 共通 | 不可 | PASS（全試行） | 第2frame | Duration::MAX |

- large viewportの第2〜15frame（可）でWindow下端が毎frame30 points、第2〜9frame（不可）で48 pointsずつ移動し、本文clip下端も追従して伸びる。第4frameは本文clip y=53.7〜569.7／623.7、操作shapeなし。上限のbody高さに達した次のframeで操作が描画された。eguiのResizeが前frameの内容高へ拡張し、現在利用可能領域をScrollAreaが使い切るという§7.6.2の仮説を実測が裏付けた。
- 第3frameからheadless root repaint_delayはDuration::MAX。通常実機の別のrepaint要求（Watcher等）がある場合には進行し得るが、当該dialog単体の要求だけでは追加frameが保証されない。したがって待機frameを増やすだけでは製品の操作到達性を保証できない。実機の表示遅延秒数は未測定。
- ja-JPのR03全文期待値修正後、640×480両可否条件は全3 OSとcoverageで全行スクロール、詳細、操作、同一／別候補再検査の期待を含めPASS。1400×1000は初期可視性でFAIL、後続の操作条件未到達。変更した診断は元の第4frameを評価しており遅延後の可視でFAILを置換していない。
- 製品コードは未変更。表示設計§8.2へA案（操作領域先行確保）を提案し、承認後の修正対象とする。

### 7.7 レイアウト修正の補完検証（承認済み、2027-01-02）

| テスト番号 | 操作・期待結果 |
|---|---|
| OPEN-UI-COV-006（既存） | 2 viewport×日英×続行可否の8条件を維持。実glyph/clip、全行到達、実操作、候補切替、旧状態／Event／ファイル比較を全件PASSさせる。第4frameの合格基準を緩和しない。初回sizing passを除き本文表示に対して固定操作領域を同時に表示し、欠落を強制追加frameで補わない。 |
| OPEN-UI-COV-007（新規） | A: 長文・詳細展開済みの有効な同一候補で640×480→1400×1000→640×480にviewport変更（Windows/Linux/macOS、日英、可／不可）。各サイズ変更後に操作が可視、不可説明の可視性・続行無効、詳細状態・候補不変、全行スクロール可能を確認。B: 短文のみの通常判断でも操作領域が確保されること、不要なスクロールや大きな余白がないことを既存表示情報と比較。いずれも実pointer、Event/Adapter呼出、旧状態・ファイルを確認する。後続再描画要求に依存して欠落が残らないこと。 |

利用者のA案承認に基づき、PR #8 HEAD `a96dd8b2417ea0ed77476ac58b0029df16013ccc` を基準に `src/open_decision_ui_tests.rs` に以下を配置する。製品コードは変更せず、追加検証を先に実行してRED／既存回帰／検証側不備を区別する。

- COV-006: 既存8条件・第4frame合格基準と最大24frameの診断を維持する。第1〜4frameで対象見出しが完全可視なのに操作が欠けたframeを記録し、第4frameで操作が揃っていても先行欠落を不合格にする。
- COV-007-A: `open_ui_cov_07_resize_and_compact` のA条件。日英×続行可否の4条件で長い実候補を検査し、640×480で詳細を実pointer操作で展開した後、640×480→1400×1000→640×480の同一判断を観測する。各サイズの最初の4frameで本文glyphがclip内に現れた際の操作領域を確認し、第4frameには本文と操作が必要。実MouseWheelによる先頭復帰・下方向スクロールと、サイズ単位のwrapped row観測、候補と詳細の保持、不可時の実続行操作による非確定を検査。最後に可は続行・不可は取消を実操作し、Event、Adapter呼出、旧状態、保存ファイルを比較する。サイズ段階の失敗を集約する。
- COV-007-B: 日英×2 viewport×続行可否の8条件で、設定欠落のみ（不可時は理由なしIncompatibleも追加）の短い実候補を検査する。第4frameに必要な全本文glyphと操作が可視であること、本文末尾glyphと最初の固定操作glyph間の距離が -1〜(2×現在のstyleのinteract_size.y + 4×item_spacing.y) logical points内であること、本文に正負のwheel入力を与えても本文clip基準の対象位置が1 point以内で不変で、全本文が可視であることを確認する。これらは余分な空白・スクロールの検出用の寛容なテスト許容値であり、新たな製品固定サイズの仕様ではない。候補・詳細・旧状態・Event・Adapter呼出・ファイルおよび最後の実操作をA同様に検査する。
- Aの4条件とBの8条件（計12条件／OS）を独立fixtureで実行し、BはAの失敗で省略しない。全3 OS・coverage CIで既存テストも確認する。追加コード配置時点では実行結果未確認。分岐未計測・全体100%未達・実機IT-01〜08未実施は維持する。

#### 7.7.1 先行RED・既存回帰の確認（2027-01-02）

対象 `4c16afc521ba662714e9a8475cdb6ca6a5331457`。[Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53166227643)、[Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53166227539)。Windows (164637793381)、Linux (164637793436)、macOS (164637793281)、coverage (164637793276) の実ログで各library 111 PASS / 2 FAIL（113件）。UT-01〜22とCOV-001〜005は全22番号・5番号PASS。

| 検証 | PASS / FAIL（各OSおよびcoverage） | 失敗箇所 |
|---|---|---|
| COV-006 | 4 / 4 | 1400×1000の日英・続行可否、第4frameで操作glyphなし |
| COV-007-A | 0 / 4 | 640×480から1400×1000への拡大第1frameで本文clipあり、続行／取消と不可時の不可説明の描画shapeなし |
| COV-007-B | 8 / 0 | なし |

COV-007-Aの初期小画面・縮小後の段階は日英・続行可否の4条件すべてPASS。全条件で拡大時の欠落を検出しているためAの最終続行／取消は未到達。COV-007-Bの短文8条件は実操作・旧状態／Event／Adapter・ファイル比較までPASS。既存COV-006の小画面4条件も維持。初期表示に加えてviewport拡大直後にも同じ欠落が発生することを確認し、A案の表示修正対象とする。実機での視認性・遅延は未測定。

fmt job 164637793039は追加テスト2 hunkの整形差分でFAIL。Clippy job 164637793372は追加テストの `Context::style()` 非推奨警告（`global_style()` へ改名）1件でFAIL。報告差分を照合してテスト側のみ修正する。期待値、観測frame、fixture、既存製品コードは変更しない。修正後CI未確認。coverage報告はテスト失敗により未生成、後続integration未実施。100%未達、branch未計測、実機IT-01〜08未実施。次工程は利用者承認後の製品表示処理の修正。

#### 7.7.2 整形後RED再確認・製品修正着手（2027-01-02）

対象 `03d451c228c24773cc174a81c8a650077f0fc6bc` の [Step 1](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53166762934) および [Coverage](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53166762924)。Windows (164639460996)、Linux (164639461079)、macOS (164639461083)、coverage (164639460539) の実ログで§7.7.1と同じ結果（library 111 PASS / 2 FAIL、UT-01〜22とCOV-001〜005 PASS、COV-006 4/8、COV-007-A 0/4・B 8/8）を確認した。fmt (164639461122) とClippy (164639460717) はPASS。

利用者承認後、表示設計§8.2.3の製品表示修正へ進む。既存テストコード・番号・期待値は変更せず、全CI結果を確認する。実機IT-01〜08と全体coverage100%は引き続き未完了。

#### 7.7.3 A案実装後のGreen確認（2027-01-02）

対象 `66736c5ab5986662a30fde5d5b44d59613a6b539`。[Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53169774212)、[Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53169774197)。

| 環境（job ID） | UT-01〜22 | COV-001〜005 | COV-006 | COV-007-A/B | 全テスト |
|---|---|---|---|---|---|
| Windows (164649042866) | 22/22 | 5/5 | 8/8 | 4/4、8/8 | 407/407 |
| Linux (164649042909) | 22/22 | 5/5 | 8/8 | 4/4、8/8 | 407/407 |
| macOS (164649042759) | 22/22 | 5/5 | 8/8 | 4/4、8/8 | 407/407 |
| coverage (164649042639) | 22/22 | 5/5 | 8/8 | 4/4、8/8 | 407/407 |

すべてlibrary 113、その他294。COVテストの独立言語processは全条件成功時のみ親testが成功する構成であり、各環境でCOV-006/007のPASSを確認した。テストコードのBlob SHA `c0d705949b0c3a37cdb664bcaca1129759353744` は先行REDから不変。Clippy (164649042931) PASS。fmt (164649042651) は既存処理の移動に伴う2 hunkのみFAIL、指摘行を整形する。整形後CIは未確認。

Coverage artifact [18413233455](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53169774197/artifacts/18413233455) の LLVM JSON で、全体line 6653/11991=55.48%（5338未実行）、region 5987/11388=52.57%、function 697/1205=57.84%、lib.rs line 803/3219=24.95%を確認した。ファイル集約の新設 `open_decision_actions`・`open_decision_body_height`（1277〜1317行）に未実行region-entryなし。JSONの実行された関数instanceはそれぞれ8174・4087回（別instanceの0回も存在する）。branch/MC/DCは総数0で未計測であり、全体100%および分岐網羅を達成したとは扱わない。

実機IT-01〜08、Windows実機のサイズ・Theme視認性、Root異常通知、SAVE-RECOVERY残検証は未完了。develop未マージ。

#### 7.7.4 整形後CIの確認（2027-01-02）

対象 `2d2242a06846dbc198cf01dbbeb12184dea587bc` の [Step 1 Framework Sample](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53170400465)、[Open commit coverage verification](https://github.com/mayusaki3/workflow-ide-framework/actions/runs/53170400442)。Windows (164650980675)、Linux (164650980945)、macOS (164650981221)、coverage (164650980131) の4環境で各407/407（library 113、その他294）、UT-01〜22およびCOV-001〜007全PASS。fmt (164650981218)、Clippy (164650980967) PASS。coverage reportの全体line 6648/11986=55.46%（5338未実行）、region 52.57%、function 57.84%、branch/MC/DC未計測。artifact 18412474876出力確認。全体100%未達。

利用者承認を受けてWindows実機準備を§5.1に具体化した。製品コードおよび自動テストは変更しない。実機結果は未取得。develop未マージ。

### 7.8 Windows実機 IT-01-00／IT-01-R01（2027-01-02）

製品基準 `2d2242a06846dbc198cf01dbbeb12184dea587bc`、隔離検証root `D:\WORKPLACE\M1SH\DEV\Backups\workflow-ide-framework\OPEN-UI\IT01-20270102-021252597`。利用者提示の準備・R01 transcriptおよび判断待ち画面（スクリーンショット 2027-01-02 085535.webp）を照合した。

- IT-01-00：PASS。Git 2.51.0.windows.1、rustc/cargo 1.95.0、detached HEAD一致、既存A/Bと独立コピー5件の全ファイル比較・Windowsビルド・準備前後の旧A/B保全を確認。実行ファイル SHA-256 `0A1C5BB3325492FA88C02D3771688CF420FB7631B06F4235DC8619BBF51FC2DA`、Cargo.lock SHA-256 `5706895CDFE367D42E3E6D43E159757E6F73B7C52BA4781467DC9B2CA4B2159C`。R01開始前に上記2件および旧baseline CSVの8ファイルのSHA-256一致を再確認。
- IT-01-R01：PASS。R01専用コピーのみのFramework設定をProject外へ退避し、退避ファイルのSHA-256 `0735CC01DA6961B439D1DB610E130613BF7E0905EC308B56756A93F1CA142F24` が元に一致。故障注入後3ファイルの比較基準を採取。
- 日本語・暗色Themeの実画面でmetadata名 Project-B、候補Root全文（折り返しあり）、設定欠落理由、既定値使用説明、続行／キャンセルの同時可視、詳細展開なしを確認。判断待ち時のタイトルはProject-A、Payload saved-A、Open success/attempt 1/1、Fail Open OFF、Registry/PanelはAを表示。画面は通常サイズの単一条件でありIT-05の全条件を代替しない。
- EventログでAのINSPECT/CHECK/OPEN_ATTEMPT/OPEN_SUCCESS/Openedを確認。B-R01はINSPECT/CHECKのみ。全試行でOPEN_ATTEMPT 1、OPEN_SUCCESS 1、Opened 1、SAVE 0、OPEN_FAILED 0。取消後の通常終了ではApplication CloseRequested → Project CloseRequested（A、saved-A、1/1）→ Project Closed → Application Closing。候補未確定・A維持を確認。Process ExitCode欄は空欄のため数値未確認（Eventによる終了順序は観測済み）。
- 終了後、独立コピー5件（故障注入済みR01の3ファイルを含む19ファイル）および旧A/B（8ファイル）の全パス・サイズ・SHA-256がそれぞれの比較基準と一致。証跡はrootの `preparation.log` と `R01\verification.log`、`R01\stdout.log`、`R01\stderr.log`、`R01\after-injection.csv` に保持。
- IT-01はR01のみ合格、R02/R03は未実施。次は独立コピーR02のFramework設定内容異常（詳細展開／折りたたみ、取消・A保持、Event・ファイル比較）を検証する。IT-02〜08、全体カバレッジ100%、Root異常通知、SAVE-RECOVERY残存検証は未完了。develop未マージ。

#### 7.8.1 Windows実機 IT-01-R02（2027-01-02）

- IT-01-R02：PASS。IT-01-00と同一の製品基準HEAD、実行ファイル・Cargo.lockのSHA-256一致を再確認。旧A/BおよびR01故障注入後を含む5独立コピーの事前比較一致。R02専用コピーの設定だけを不正TOML（閉じ括弧のないテーブル宣言）に変更。元設定をProject外に保全（SHA-256 `0735CC01DA6961B439D1DB610E130613BF7E0905EC308B56756A93F1CA142F24`）、注入後設定SHA-256 `80097F455164611667E523D478561808FA58F33AD0923B69C3CCDA6414A85ACD`、他ファイル不変。
- 日本語・暗色Themeの実画面（利用者提示のスクリーンショット 2027-01-02 090449.webp、090502.webp）で、metadata名Project-B、候補Root全文、Framework設定内容異常の定型理由、復旧用既定値使用説明、続行／取消の同時可視を確認。詳細の折りたたみ状態と展開状態（実TOML解析エラー、line 1 column 11、unclosed table、期待する閉じ括弧）を確認。詳細理由には解析エラーのDebug表現のエスケープ文字も表示される。現行の詳細値をそのまま表示する設計に沿い、可読性の改善余地として区別する。再折りたたみ後の個別画像は未取得。
- 判断待ち中はProject-A・saved-A・1/1・Fail Open OFF。候補B-R02のINSPECT/CHECKのみが発生し、OPEN_ATTEMPT 1、OPEN_SUCCESS 1、Opened 1、SAVE 0、OPEN_FAILED 0（Aの初回Openのみ）。取消後のApplication CloseRequested → Project CloseRequested（A、saved-A、1/1）→ Project Closed → Application Closingの順序およびExitCode 0を確認。
- 終了後の独立コピー5件（19ファイル、R01/R02注入後基準）と旧A/B 8ファイル、計27ファイルの全パス・サイズ・SHA-256一致。証跡は同じ検証rootの `R02\verification.log`、`R02\stdout.log`、`R02\stderr.log`、`R02\after-injection.csv`、`R02\framework_settings.original.toml` に保持。
- IT-01のR01/R02の2試行が合格。次はR03（Save ID不一致、両IDの詳細展開→折りたたみ、取消）。IT-01全体・IT-02〜08、全体coverage100%、Root異常通知、SAVE-RECOVERY残存検証は未完了。develop未マージ。

#### 7.8.2 Windows実機 IT-01-R03／R03-R1（2027-01-02）

- 初回R03はProject-Aの先行Openを失念したため、初期状態からB-R03を検査した試行となった。利用者提示の画面（スクリーンショット 2027-01-02 091256.webp、091314.webp）で詳細折りたたみ・展開と両Save ID表示を確認したが、A保持の判定には使用しない。再実行時の `R03 already exists. Do not overwrite.` は検証成果の上書き防止であって製品障害ではない。
- R03-R1では追加故障注入を行わず、R03既存注入後比較基準と元A/Bを含む全27ファイル一致を開始前に確認した。基準HEAD `2d2242a06846dbc198cf01dbbeb12184dea587bc`、スクリプトのバイナリ／Cargo.lock照合を通過。Project Save ID `save-1798470228740526000-4`、Framework Save ID `save-1798470228740526000-999` をログで確認。
- 再試行の画面（スクリーンショット 2027-01-02 091748.webp、日本語・暗色Theme）で候補metadata名 Project-B、Root全文、Save ID不一致の定型理由、両IDがログと一致、既定値使用説明、続行／取消を確認。現行Project-A・saved-A・1/1・Fail Open OFF・AのRegistryを確認。初回の折りたたみ／展開画像と再試行の展開画像はあるが、再試行の展開後に再度折りたたんだ操作の結果は利用者確認待ち。
- R03-R1ではAの初回Openのみ：OPEN_ATTEMPT/OPEN_SUCCESS/Opened各1、SAVE/OPEN_FAILED各0、B-R03はINSPECT/CHECKのみ。取消後のApplication CloseRequested → Project CloseRequested（A、saved-A、1/1）→ Project Closed → Application Closing、ExitCode 0を確認。終了時の独立コピー19ファイル＋元A/B 8ファイルの全パス・サイズ・SHA-256一致（27/27）。
- 初回R03の証跡・比較基準を上書きせず、再試行の証跡をrootの `R03-R1-20270102-091648449\verification.log`、`stdout.log`、`stderr.log` に分離した。R03の表示・状態・Event・保存保全・終了の確認条件は合格。展開→再折りたたみの実操作について利用者確認後にR03及びIT-01全体の完了判定を行う。IT-02〜08、全体coverage100%、Root異常通知、SAVE-RECOVERY残存検証は未完了、develop未マージ。

#### 7.8.3 IT-01完了判定（2027-01-02）

利用者からR03-R1の詳細展開後の再折りたたみ操作が正常に行えた旨の回答を得た。再折りたたみ後の個別画像は追加取得していないが、利用者実操作確認・前掲画面・Event・ファイル比較を併せてR03-R1をPASS、IT-01のR01/R02/R03全3試行をPASSと確定する。初回R03の操作漏れは不採用試行のまま保持し、合格数に加算しない。IT-02〜08、全体coverage100%、Root異常通知とSAVE-RECOVERY残存検証は未完了、develop未マージ。

## 8. 参照元

- [Application / Project仕様](../02_仕様/02_Application_Project.md)
- [Open判断画面 表示設計](../02_仕様/02_Application_Project_Open判断画面_表示設計.md)
- [Application / Project SAVE-RECOVERY テスト仕様](02_Application_Project_SAVE-RECOVERY_テスト仕様.md)
- [Application-level Public I/F テスト仕様](02_Application_Public_IF_テスト仕様.md)
- [SAVE-RECOVERY 結合テスト仕様](SAVE-RECOVERY_結合テスト仕様.md)
- [PR #8](https://github.com/mayusaki3/workflow-ide-framework/pull/8)
- [基準ソース src/lib.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/316cd0013f7b93aaf2a58f09d789391cd5ccda93/src/lib.rs#L3064)
- [project_open.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/316cd0013f7b93aaf2a58f09d789391cd5ccda93/src/project_open.rs)
- [project_controller.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/316cd0013f7b93aaf2a58f09d789391cd5ccda93/src/project_controller.rs)
- [project_resource.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/316cd0013f7b93aaf2a58f09d789391cd5ccda93/src/project_resource.rs)
- [resource_journal.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/316cd0013f7b93aaf2a58f09d789391cd5ccda93/src/resource_journal.rs)
- [localization.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/316cd0013f7b93aaf2a58f09d789391cd5ccda93/src/localization.rs)
- [src/application_exit_tests.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/316cd0013f7b93aaf2a58f09d789391cd5ccda93/src/application_exit_tests.rs)
- [tests/project_open.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/316cd0013f7b93aaf2a58f09d789391cd5ccda93/tests/project_open.rs)
- [tests/project_open_commit.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/316cd0013f7b93aaf2a58f09d789391cd5ccda93/tests/project_open_commit.rs)
- [examples/verify_save_recovery.rs](https://github.com/mayusaki3/workflow-ide-framework/blob/316cd0013f7b93aaf2a58f09d789391cd5ccda93/examples/verify_save_recovery.rs)

---

[目次](../目次.md) > [テスト仕様](../目次.md#テスト仕様) > Application / Project Open判断画面 テスト仕様

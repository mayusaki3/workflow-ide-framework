<!--
HLDocS:LLM-MANAGED
doc_id: doc-20261125-121400Z-9B4E
lang: ja-JP
canonical_title: Application / Project SAVE-RECOVERY テスト仕様
document_type: testspec
canonical_document: true
transport: [true_out]
-->

[目次](../目次.md) > テスト仕様 > Application / Project SAVE-RECOVERY テスト仕様

# Application / Project SAVE-RECOVERY テスト仕様

単体テストのカバレッジ100%を合格条件とする。各検証単位の列挙条件は個別に検証する。領域間の実連携は結合テストで検証する。

## SAVE-RECOVERY-UT-SPEC-02-001 ルート異常時の状態保持
<!-- hldocs:sec_id=sec_e157eb7f35e664379a4b9553 -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_e157eb7f35e664379a4b9553 -->

### 前提条件

編集中のProjectが存在する。

### 検証内容

Rootの消失・アクセス不能を個別に通知し、既存Openによる開き直しの成功・失敗・取消およびSave As要求を評価する。共通Open契約の検証として通常Openと同一RootのOpenを比較し、3種類のDirtyを個別に設定した場合とCleanの場合、破棄承認・取消、互換性検査・整合性検査およびOpen確定の失敗、Open判断待ち・取消を個別に評価する。CloseのDirty確認でも同じ確認契約を評価する。

Open確定用Adapterの検証では、状態を保持するテストAdapterを用い、通常保存と保存世代方式それぞれで、検査成功・失敗、Framework候補構築／世代検証失敗、確認待ち・取消、`open_project_data()`の成功・失敗を個別に評価する。直接Openと利用者判断後のaccept_openで呼出順・回数・引数・確定前後の状態を観測する。Dirty確認の未承認状態で確定できないことも確認する。

### 期待結果

Closeせずmetadata、Framework状態、Registry、Application状態、未保存変更を保持する。通常Resource通知と区別する。通常Open・同一RootのOpen・Closeは共通Dirty確認を使用し、Cleanの場合はDirty確認を要求しない。検査によって保存済みデータや旧Application管理状態を変更せず、破棄承認のみでは旧状態・Dirtyを消去しない。Open成立まで旧Projectを保持する。失敗・取消時は旧ProjectおよびDirtyを維持し、成功時は新規セッションとする。Root異常のみでSave Asを拒否しない。共通契約は基本仕様 §2.9、§2.10、§2.12、§2.15に従う。

`open_project_data()`は全検査・必要な承認・Framework候補構築成立後に1回だけ呼び出す。通常保存ではRootとdata_contextが同一、保存世代方式ではRootと検証済みgenerationのdata_contextを区別し、保存済みversion（設定あり／なし）を渡す。検査・候補構築・世代検証失敗、判断待ち、取消では呼び出さない。Adapter失敗時は旧metadata・session・Registry・Framework設定・Application編集・Dirty・保存済みデータを維持する。成功時はApplicationとFrameworkの両状態を切り替えてOpened通知可能となる。変換が必要な場合も承認範囲内のメモリ上の変換に限り、保存済みデータを変更しない。

### テストコード対応

Open確定契約のテストは `tests/project_open_commit.rs` に配置し、新必須Adapter methodおよびControllerのDirty承認引数を使用する。Cargoの自動検出対象として既存テストと共に実行する。

| テスト番号（SAVE-RECOVERY-UT-SPEC-02-001の枝番） | 検証内容 |
|---|---|
| 01 | 3 owner別Dirty、通常／同一Root OpenとCloseの確認 |
| 02 | Cleanの即時Open、version有無、引数・順序 |
| 03 | 同一Root Open成功と未保存編集破棄 |
| 04 | 互換性・整合性検査および確定の各失敗 |
| 05 | Framework候補Registry不整合 |
| 06 | 判断待ち、Dirty未承認拒否、承認済み変換 |
| 07 | 非互換候補の確定拒否 |
| 08 | 世代保存の即時／判断後Openおよび読み込み位置 |
| 09 | 世代検査／確定失敗 |
| 10 | 世代候補の検査後変更 |
| 11 | 判断承認後の通常／世代Open確定失敗 |
| 12 | Root消失によるOpen失敗と復帰後の開き直し |
| 13 | Current ProjectなしでのOpen確定失敗 |
| 14 | 不整合候補のOpen可否（can_open true／false） |
| 15 | Rootがディレクトリでない場合のOpen失敗・状態保持 |
| 16 | Root消失・欠落なしのSave As救出成功／失敗と再Open |
| 17 | 検査済み候補のRoot／結果改変を拒否し、失敗した確定権の再利用を拒否 |
| 18 | 判断待ち中の通常保存metadata変更／消失による確定拒否 |
| 19 | 同一内容でも別の確定世代に変更された場合の確定拒否 |
| 20 | 判断待ち中の確定世代pointer消失／不正化による確定拒否 |
| 21 | 保存世代のApplication互換性・整合性が成立しない場合のOpen拒否 |
| 22 | 検査済みOpen候補の明示取消による確定権の無効化 |

上記はController・Adapter境界の先行テストである。15はディレクトリ種別異常の検証であり、OS権限によるアクセス不能通知の検証を代替しない。16は欠落がないSave AsのController境界に限定する。UIでの取消、Root異常通知、Watcher／Openedを含む実連携、欠落を伴うSave Asの同意および残存分岐の網羅確認は別途必要であり、本一覧のみで合格とはしない。

### 残存経路の検証方法

- 21：既存の保存世代用テストAdapterで非互換・変換済み・不整合の結果を個別に返す。旧Project、全ownerのDirty、Registry、Application編集、保存済みファイルを保持し、確定API未呼出で拒否することを確認する。既存の保存世代Open条件を変更しない。
- 22：crate内の単体テストで実際のOpen判断待ち候補を生成して `discard_pending_open` を呼び、旧状態を保持し、取消済み候補のaccept_openが拒否されることを確認する。再検査後の正規Openは許可されることも確認する。Public APIは追加しない。実際のUI取消とOpened通知抑止はIT-SPEC-001/001-02で別に検証する。
- 保存形式検出と確定世代再取得の間だけで発生するpointer消失は、現行コードに同期点がないため通常の自動テストで決定的に再現できない。既存の20は判断待ち中の消失を対象とし、この経路の代替ではない。デバッガ等で当該位置を停止させ、隔離した検証Projectでpointerを消失させて失敗・旧状態保持を確認する。計測付き実行で未実行行が解消されたかは別に確認する。
- UIによる承認・取消、イベント・Watcher・Workspace境界の実連携は既存のIT-SPEC-001/001-01〜06で確認する。実機結果だけで未計測の単体カバレッジを合格扱いしない。

21は `tests/project_open_commit.rs`、22は `src/lib.rs` の `#[cfg(test)]` 内に配置した。22は同一Rootの実保存済みProjectで取消、再確定拒否、再検査後の正規Openを検証する。3 OSで21・22が合格したことをCI run 50828804628で確認済み。coverage run 50828804627も成功した。ただしカバレッジ100%条件は未達であり、維持する。

## SAVE-RECOVERY-UT-SPEC-02-002 復旧対象の判定
<!-- hldocs:sec_id=sec_f8ef31fd51c296a4f223131b -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_f8ef31fd51c296a4f223131b -->

### 前提条件

メモリ上の編集状態、アクセス可能なファイル、取得不能なファイルを含むProject。

### 検証内容

Project metadata、Framework管理状態、Registry、Application管理状態、アクセス可能なResource、取得不能なファイルを個別に評価する。ApplicationProjectAdapterが復旧可能・不能と判定する場合も比較する。

### 期待結果

メモリ状態とアクセス可能なファイルを保存対象とし、Resource IDと参照を維持する。Application固有データはAdapterが扱い、Frameworkは内部形式を解釈しない。取得不能内容を明示し、空データで暗黙に置換しない。

## SAVE-RECOVERY-UT-SPEC-02-003 欠落の通知と同意
<!-- hldocs:sec_id=sec_4e4603724a0a2d49b3209a73 -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_4e4603724a0a2d49b3209a73 -->

### 前提条件

復旧不能な対象が存在する。

### 検証内容

欠落対象と影響の通知、明示同意、同意なし、取消、同意後の対象外欠落、保存処理失敗を個別に評価する。

### 期待結果

欠落と影響を識別でき、明示同意なしでは部分保存を確定しない。同意対象外の欠落を暗黙に許容せず、同意済み欠落と保存失敗を区別する。

## SAVE-RECOVERY-UT-SPEC-02-004 保存世代と確定境界
<!-- hldocs:sec_id=sec_325de8e019361e4562e94098 -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_325de8e019361e4562e94098 -->

### 前提条件

新旧ルート、保存対象、Dirty状態が存在する。

### 検証内容

保存対象の全成功、各保存対象の単独失敗、世代不整合、確定前の状態参照、中止を個別に評価する。保存候補準備・永続化・確定記録更新の各失敗を区別する。Project metadata、Framework管理状態、Application管理状態のDirtyを個別および組合せで評価し、Missingのみの場合と未保存編集が残る場合を比較する。

### 期待結果

合意対象の保存成立と世代整合時のみ確定する。確定前にルートを切り替えず、元保存内容と論理参照を維持し、未確定先を正常Projectと扱わない。中止・失敗時はメモリ状態とDirtyを維持し、成功時は成立範囲のみDirty解除する。欠落を完全復旧と扱わない。MissingのみではDirtyを維持せず、未保存のメモリ編集に対応するDirtyは維持する。

## SAVE-RECOVERY-UT-SPEC-02-005 保存結果とlifecycle通知
<!-- hldocs:sec_id=sec_fb9237d862d88c0681d0d45a -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_fb9237d862d88c0681d0d45a -->

### 前提条件

Save As要求が存在する。

### 検証内容

完全保存、同意済み欠落保存、同意なし、取消、保存失敗を個別に評価する。保存確定前後のSavedAs通知と通知時に参照可能なCurrent Project Rootを確認する。

### 期待結果

完全保存と欠落保存を区別して新ルートへ切り替える。同意なし・取消・失敗は未確定で旧ルートを維持する。両保存成立をSave As成功とし、復旧の完全性は保存結果で区別する。欠落参照を保持し、両保存成立で確定後に既存SavedAsを通知し、通知時には新ルートを参照できる。確定前には通知しない。専用イベントは追加せず、同意なし・取消・失敗ではSavedAsを通知しない。

## SAVE-RECOVERY-UT-SPEC-02-006 新ルート参照とMissing維持
<!-- hldocs:sec_id=sec_b45ec7593713bcc2c4590443 -->
<!-- hldocs:ref=doc-20261124-020300Z-SR02#sec_b45ec7593713bcc2c4590443 -->

### 前提条件

Missing Resourceと相対パスを保持するProject。

### 検証内容

Save As成立後の参照解決と検証前の状態を評価する。旧ルートの同一相対パスにのみ実体がある場合、新ルートに実体が再出現したが未検証の場合も個別に評価する。

### 期待結果

新ルートの相対パスを基準とし旧絶対パスを固定しない。保存成立だけではAvailableに変更しない。

---

[目次](../目次.md) > テスト仕様 > Application / Project SAVE-RECOVERY テスト仕様

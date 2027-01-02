<!--
HLDocS:LLM-MANAGED
doc_id: doc-20261002-kairi-app-project
lang: ja-JP
canonical_title: Application / Project 仕様
document_type: spec
canonical_document: true
-->

[目次](../目次.md) > [仕様目次](./仕様目次.md) > 第2章 Application / Project

# 第2章 Application / Project

## 2.1 位置付け

本章は、`Application`（アプリケーション）と`Project`（プロジェクト）の基本契約を定義する。

利用アプリケーションはKairiを組み込み、アプリケーション固有機能とKairiの共通機能を組み合わせる。`Project`はKairiと利用アプリケーションが責務を分担して管理するデータ単位とする。

## 2.2 Application

利用アプリケーションはKairiの`Application`を生成し、アプリケーション情報、必要な公開機能、`ApplicationProjectAdapter`を登録して`run()`を呼び出す。

`Application ID`は利用アプリケーションを識別するstable opaque IDとし、表示名とは分離する。Project互換性判定にも使用する。

Kairi内部のnative UI lifecycleはKairiが管理し、利用アプリケーションが直接管理することを基本契約としない。

## 2.3 Application metadata

利用アプリケーションは少なくとも次の情報をKairiへ設定できる。

| 項目 | 用途 |
|---|---|
| `Application ID` | 利用アプリケーションの識別、Project互換性判定 |
| `Application Name` | 表示名 |
| `Application Version` | 利用アプリケーションのバージョン |
| `Description` | 必要に応じてProject metadata等で使用 |
| `Language` | Application / Project metadataで使用 |

Kairi自身のバージョンは`FrameworkInfo`から利用アプリケーションが参照できる。

Kairiのバージョンをエンドユーザーへ表示・公開する方法は利用アプリケーションが所有する。Kairiは特定のAbout画面またはバージョン表示を必須としない。

## 2.4 Menu / Command

KairiはApplication levelの`Menu`（メニュー）と`Command`（コマンド）の基盤を提供する。

利用アプリケーション固有の操作は`Command`として登録し、Kairi標準Menuまたは利用アプリケーション独自Menuへ配置できる。

Kairi標準のProject lifecycle操作はKairiが提供する。

- New Project
- Open Project
- Save
- Save As
- Project Properties
- Close Project
- Exit

表示定義と処理を分離し、利用アプリケーション固有処理をKairi内部実装へ直接組み込まない。

## 2.5 Status

`Status`（ステータス）はApplication全体から確認できる軽量な状態表示とする。

利用アプリケーションはStatus itemを登録し、実行中にvalueとvisibilityを更新できる。

Statusは通知履歴またはログの代替としない。

## 2.6 Application lifecycle Event

利用アプリケーションへ次のApplication lifecycle Eventを通知する。

- `Starting`
- `Started`
- `CloseRequested`
- `Closing`

Eventは状態変化の通知とし、Kairiの終了判定を上書きするinterceptorとはしない。

`Closing`はProject dirty confirmation等を通過し、Application終了が確定した時点で通知する。

## 2.7 Projectの管理モデル

`Project`は、KairiのProject固有状態、利用アプリケーション固有データ、Project Resourceを一つのProject Rootで協調管理する単位とする。

保存済みProjectの基本構造は次のとおりとする。

```text
<Project Root>/
├─ project.toml
├─ framework/
│  └─ framework_settings.toml
├─ resources/
└─ application/
```

各領域の所有者は次のとおりとする。

| 領域 | 所有者 | 内容 |
|---|---|---|
| `project.toml` | Kairi | Project metadata、Application metadata、保存識別情報 |
| `framework/` | Kairi | Kairiが管理するProject固有状態 |
| `resources/` | Kairi / 利用アプリケーション | Project Resource領域 |
| `application/` | 利用アプリケーション | Application固有Project data |

KairiはProject RootとProject lifecycleを管理する。

利用アプリケーションは`application/`以下を自由に使用できる。Kairiはその内部file構造、データの意味、migrationを解釈または所有しない。

`resources/`は`application/`とは別のProject Resource領域とし、Resource仕様は第5章で定義する。

## 2.8 Project metadata

保存済みProjectでは`project.toml`を必須とする。

`project.toml`はProject metadataとApplication metadataを保持する。Project format versionがKairiの対応範囲より新しい場合は推測して読み込まず、Openを停止する。

Application IDが現在の利用アプリケーションと異なるProjectは、その利用アプリケーションのProjectとしてOpenしない。

Application data versionは利用アプリケーションによる互換性判定のための情報として保持する。version差だけを理由にKairiがApplication dataを変換しない。

## 2.9 ApplicationProjectAdapter

利用アプリケーション固有Project dataは`ApplicationProjectAdapter`境界を介してKairiと協調管理する。

利用アプリケーションは次を担当する。

- 新規ProjectのApplication data初期化
- 保存済みApplication dataの互換性判定
- Application dataの整合性判定
- Open時のApplication dataの読み込みと切替確定
- Application dataのSave
- Application dataのSave As

KairiはApplication dataの意味、migration、内部保存形式を所有しない。

Open対象のApplication dataの互換性・整合性検査は非破壊とする。検査中は保存済みデータおよびCurrent ProjectのApplication管理状態（編集中のデータ、未保存変更、Dirtyを含む）を変更しない。検査とCurrent Projectの切替確定は分離する。Application固有状態の管理は利用アプリケーションの責務とし、KairiにApplication固有状態の退避・復元機構を設けない。

### Open確定用Adapter I/F（実装前設計）

`ApplicationProjectAdapter`に以下の必須methodを追加する。検査用methodの役割は変更しない。

```rust
fn open_project_data(
    &mut self,
    project_root: &ProjectContext,
    data_context: &ProjectContext,
    stored_data_version: Option<&str>,
) -> Result<(), Self::Error>;
```

| 引数・戻り値 | 契約 |
|---|---|
| `project_root` | Open対象のProject Root。通常のProject Resource参照の基準 |
| `data_context` | 検査・検証済みApplication dataの読み込み位置。通常保存では`project_root`と同一、保存世代方式では検証済みgenerationのProjectContext |
| `stored_data_version` | Open対象の保存済みApplication data version。未設定の場合は`None` |
| `Ok(())` | Application dataの読み込みおよびApplication管理状態の切替が成立したことを示す |
| `Err(error)` | Openが成立しないことを示す。旧Application管理状態（未保存変更・Dirtyを含む）を維持する |

利用アプリケーションは対象のデータを読み込み、必要な変換を候補状態で実施し、成立に必要な処理がすべて成功した場合にだけApplication管理状態を置き換える。既存の利用者判断の範囲を超える変換や修復は行わない。OpenはSaveではなく、保存済みデータを書き換えない。候補管理はmethod内または利用アプリケーション内部で完結し、Framework向けの準備／確定／取消APIは追加しない。Application固有状態が存在しないAdapterも明示的に`Ok(())`を返す。

## 2.10 Project dirty state

Project全体のdirty stateは次の3つを分離して管理する。

- Project metadata
- Kairi管理状態
- Application管理状態

Project全体がdirtyかどうかは、この3状態の論理和とする。

各ownerの保存が成功するまで対応するdirty stateをclearしない。

Current Projectがdirtyの場合、通常Open、同一Projectの開き直し、CloseおよびApplication終了では共通のdirty confirmationを適用し、既存の確認UIを再利用する。未保存変更の破棄に対する承認は操作の継続を許可するものであり、承認のみで旧Projectの状態やDirtyを消去しない。操作の確定前に失敗または取消となった場合はCurrent Projectと未保存変更およびDirtyを維持する。

## 2.11 New Project

New ProjectではProject metadataとKairi管理状態を生成し、`ApplicationProjectAdapter`へApplication dataの初期化を要求する。

新規Projectは保存場所を即時決定する方式と、未保存状態で開始して後から保存場所を決定する方式を扱える。

保存場所を選択する必要がある場合、v0.1.0ではKairiが標準Project dialogを提供する。

## 2.12 Open Project

Openでは`project.toml`を先に読み、Project formatとApplication IDを検証する。

その後、Kairi管理状態を読み込み、`ApplicationProjectAdapter`へApplication dataのcompatibilityとconsistencyを問い合わせる。

Kairi管理状態の欠損・不整合、Application dataの変換・非互換・不整合、未完了のResource operation等により利用者判断が必要な場合は、Openを即時完了せず判断可能な状態を上位UIへ返す。

**Open判断画面**

KairiはOpenに利用者判断が必要な場合、標準のOpen判断画面を表示する。

| 要件番号 | 要件 |
|---|---|
| OPEN-UI-REQ-01 | Open対象の候補Project名を表示する。 |
| OPEN-UI-REQ-02 | Open対象の候補Project Rootのフルパスを表示する。 |
| OPEN-UI-REQ-03 | 利用者判断が必要となった具体的な理由を表示する。 |
| OPEN-UI-REQ-04 | 複数の判断理由が存在する場合はすべて表示する。 |
| OPEN-UI-REQ-05 | Open不可の場合はその理由を明示し、続行操作を無効化する。 |
| OPEN-UI-REQ-06 | 日本語・英語の既存多言語化機構に対応する。 |
| OPEN-UI-REQ-07 | 既存のOpen判定、取消、Dirty確認およびApplication終了処理を変更しない。 |

表示情報はCurrent Projectではなく、検査済みの候補Projectから取得する。判断理由はFramework設定、Application data、Resource操作の順に示す。Applicationから提供された詳細理由は通常表示に含め、理由が提供されていない場合も共通説明を表示する。

続行可否は既存のOpen可能条件に従い、表示処理独自の判定を設けない。続行操作の表示文言は「続行して開く」とする。Framework設定に復旧用の既定値を使用する場合は、続行時に使用することを判断理由の中で明示する。Open不可の場合もすべての判断理由を確認でき、キャンセル操作は有効とする。

Save ID不一致時は通常表示に不一致の説明を示し、利用者が展開できる詳細表示にProject Save IDとFramework Save IDを示す。Framework設定内容異常およびResource操作の技術的詳細も同様に、詳細情報がある場合に展開可能とする。詳細表示は初期状態で折りたたみ、永続化せず、Open可否や操作処理に影響させない。利用者判断に必要な説明を詳細表示だけに置かない。

表示によって候補Projectを確定せず、保存済みデータまたはCurrent Projectの状態を変更しない。表示設計の詳細は[Application / Project Open判断画面 表示設計](02_Application_Project_Open判断画面_表示設計.md)を参照する。

Current Projectが存在する場合は§2.10の共通dirty confirmationを適用する。旧Projectを先にCloseせず、検査・利用者判断・新Projectの確定に必要な処理が成立するまで旧Projectのmetadata、Framework管理状態、Application管理状態、Resource Registry、未保存変更およびDirtyを維持する。

必要な利用者承認を得てOpen可能条件を満たした後、次の順序で確定する。

1. Framework側の候補session、metadata、settings、Resource Registryを構築し、確定に必要な失敗可能な検証を完了する。既存の保存世代検証・承認済み候補の照合を維持する。本変更は保存世代方式の既存Open可能条件を拡張しない。
2. `open_project_data()`を1回呼び出す。検査失敗・利用者判断待ち・取消・Framework候補構築失敗時には呼び出さない。
3. `Err`の場合は旧Projectを維持してOpen失敗を返す。`Ok(())`の場合は追加の失敗可能なOpen確定処理を挟まず、構築済みのFramework候補をCurrent Projectへ置き換える。
4. 両者の確定後に既存`Opened`を通知する。

通常の即時Openと利用者判断後のOpenは同一の確定処理を使用する。`ProjectController::open()`と`accept_open()`を経由する場合も、Dirty確認およびOpen可能条件を迂回してはならない。`accept_open()`にもAdapterを渡す。Openが失敗または取消となった場合は旧Projectを維持し、`Opened`を通知しない。WorkspaceのUI復元は既存仕様との整合確認対象とし、ここではその失敗時契約を変更しない。

同一Project Rootを指定する開き直しも通常Openと同じ処理を使用する。成功時は新規Project sessionとし、旧sessionのRegistry、Watcherおよび検証状態を引き継がず新sessionで構築する。専用Reload／復旧処理は設けない。

Open対象のProject Rootを選択する操作にはKairi標準Project dialogを使用する。

## 2.13 Save

SaveではKairi管理状態とApplication管理状態を同一Projectとして協調して保存する。

概念上、次の順序で保存する。

1. Application dataを保存する。
2. Applicationから実際に保存したdata versionを受領する。
3. Kairi管理状態を保存する。
4. `project.toml`を最後に保存する。
5. 合意された保存対象の全処理が成功し、保存が確定した後に、対応する保存済み範囲のdirty stateをclearする。

Project全体を一括rollbackするtransactionは要求しない。途中失敗時はdirty stateを維持する。

未保存Projectで保存場所が必要な場合はKairi標準Project dialogで保存先を決定する。

## 2.14 Save As

Save Asでは新しいProject RootへProjectを保存する。保存対象の確定と保存処理の成功を区別し、合意された保存対象の全処理が成功して保存が確定した後にのみCurrent Project Rootを切り替える。

Application dataはKairiがblind copyせず、`ApplicationProjectAdapter`のSave As境界を使用する。

保存対象のProject ResourceはKairiが新しいProject Rootへ複製する。

Project Root消失時の復旧、欠落対象の明示と同意、保存結果およびDirtyの扱いは[Application / Project SAVE-RECOVERY仕様](02_Application_Project_SAVE-RECOVERY_仕様.md)に従う。

保存先Project Rootの選択にはKairi標準Project dialogを使用する。

## 2.15 Close Project

Closeでは§2.10の共通dirty confirmationを適用する。

dirty confirmationを通過し、Project sessionを実際に破棄した後にClose完了とする。

Application終了時にも§2.10の共通契約を適用する。

## 2.16 Project lifecycle Event

利用アプリケーションへ次のProject lifecycle Eventを通知する。

- `Created`
- `Opened`
- `Saved`
- `SavedAs`
- `CloseRequested`
- `Closed`

Project operationが失敗した場合、対応する成功Eventは通知しない。

Openで利用者判断が必要な間は`Opened`を通知せず、Openが実際に成立した後に通知する。

Closeでは`CloseRequested`と`Closed`を分離し、dirty confirmation中は`Closed`を通知しない。

## 2.17 Project dialog

v0.1.0では、Kairi自身のProject lifecycleに必要な標準Project dialogをKairiが提供する。

対象は少なくとも次の操作とする。

- New Projectで保存場所を必要とする場合
- Open Project
- 未保存ProjectのSave
- Save As

Project dialogはProject Rootを選択するためのKairi内部UIであり、利用アプリケーションへ汎用file/resource selectorとして公開するPublic I/Fとは区別する。

Project dialogでは、Main Windowと共通のWorkspaceおよびPanel Container機構を使用する仮実装を行い、Dialog内でのWorkspace構成を検証する。

この仮実装に固有のDialog公開APIは固定しない。Workspaceの識別、Layoutおよび所有・表示lifetimeの基本契約は第3章Workspace仕様に従う。

利用アプリケーションへ提供する汎用dialog Public I/Fはv0.1.0の必須範囲に含めない。

## 2.18 Project Properties

KairiはProject name / descriptionを編集する標準Project Properties UIを提供する。

利用アプリケーションが独自Project Properties UIを使用する場合は、KairiからProject情報を受け取り、画面全体を利用アプリケーション側で構成できる。

独自UIを使用する場合も、Project metadataの所有者はKairiとする。

## 2.19 Public I/F

本章の公開型、method、Event payload、戻り値および厳密な発火条件は[Application / Project API Reference](Reference/01_Application_Project_API.md)で定義する。

Application levelのMenu / Command、Status、Application lifecycle Event、Project lifecycle Eventの設計上の背景は[Application-level Public I/F設計](02_Application_Public_IF_設計.md)を参照する。

利用アプリケーションはKairi内部実装を直接変更せず、本章から参照されるPublic I/Fを通じてApplication / Project機能を利用する。

---

[目次](../目次.md) > [仕様目次](./仕様目次.md) > 第2章 Application / Project

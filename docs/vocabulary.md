# 辞書の範囲と手入れ

打継は、サービスの表示名、略称、読み、コードで使う識別子を区別します。辞書を更新するのはビルド時です。入力中の外部照会、本文の記録、利用者ごとの入力からの自動学習は行いません。

## クラウド

同梱の [76語](../reference/terms.json) と [AWS の追加語](../data/aws.json) のうち AWS 関連の61表示には、[個別の確認先と長い名称](../data/aws-sources.tsv) を付けています。例えば [Amazon S3](https://docs.aws.amazon.com/AmazonS3/latest/userguide/Welcome.html) と長い名称 Amazon Simple Storage Service を保持し、`s3:GetObject` や `s3://demo/path` は原文のままにします。追加のカタカナ読みは [readings.tsv](../data/readings.tsv) にあります。

[cloud.tsv](../data/cloud.tsv) には次の448表記を収録しています。内訳にはブランド名、機能名、事業者を添えた表記、略称や旧称も含みます。各社のサービスの総数を表すものではありません。

| 出典 ID | 表記数 | 主な確認先 | 入力例 |
|---|---:|---|---|
| aws | 196 | [AWS 製品一覧](https://aws.amazon.com/products/)、[SageMaker](https://aws.amazon.com/sagemaker/)、[AWS Secrets Manager](https://aws.amazon.com/secrets-manager/)、[AWS Management Console](https://aws.amazon.com/console/) | `sagemakerai` → Amazon SageMaker AI |
| google | 91 | [Google Cloud 製品](https://cloud.google.com/products)、[Compute Engine](https://cloud.google.com/compute)、[Secret Manager](https://cloud.google.com/secret-manager/docs/overview) | `gcp` → Google Cloud、`pubsub` → Pub/Sub |
| oci | 68 | [Oracle Cloud](https://www.oracle.com/cloud/)、[Kubernetes Engine](https://www.oracle.com/cloud/cloud-native/kubernetes-engine/)、[Object Storage](https://www.oracle.com/cloud/storage/object-storage/)、[Registry](https://docs.oracle.com/en-us/iaas/Content/Registry/Concepts/registryoverview.htm) | `oke` → OCI Kubernetes Engine |
| azure | 93 | [Azure ドキュメント](https://learn.microsoft.com/en-us/azure/)、[Microsoft Foundry](https://learn.microsoft.com/en-us/azure/ai-foundry/what-is-azure-ai-foundry) | `aks` → Azure Kubernetes Service |

- AWS の長い名称17件は、空白なしの英字でも入力できます。`awsidentityandaccessmanagement` は [AWS Identity and Access Management](https://docs.aws.amazon.com/IAM/latest/UserGuide/introduction.html) です。`AWS IAM` は長い名称を、旧称 [AWS Single Sign-On](https://aws.amazon.com/blogs/security/introducing-aws-single-sign-on/) や `AWS SSO` は AWS IAM Identity Center を候補に出します。
- [AWS SDK の言語別名称](https://docs.aws.amazon.com/sdkref/latest/guide/overview.html) は、例えば `awssdkpython` で [AWS SDK for Python](https://aws.amazon.com/sdk-for-python/)、`awssdkjsv3` で [AWS SDK for JavaScript v3](https://docs.aws.amazon.com/sdk-for-javascript/v3/developer-guide/welcome.html) と入力できます。`rdspostgres` は [Amazon RDS for PostgreSQL](https://aws.amazon.com/rds/postgresql/)、`rdsdb2` は [Amazon RDS for Db2](https://aws.amazon.com/rds/db2/) です。`boto3.client('s3')` や [CDK コマンド](https://docs.aws.amazon.com/cdk/v2/guide/ref-cli-cmd.html) の `cdk diff` は原文を保ちます。
- [S3 のストレージクラス](https://aws.amazon.com/s3/storage-classes/) では `s3standardia` → S3 Standard-IA、`s3intelligenttiering` → S3 Intelligent-Tiering と入力できます。`GLACIER_IR` 等の識別子は保持します。[AWS CLI v2](https://aws.amazon.com/blogs/developer/aws-cli-v2-is-now-generally-available/)、[AWS CLI version 2](https://docs.aws.amazon.com/cli/latest/userguide/cliv2-migration.html)、[AWS Tools for PowerShell](https://aws.amazon.com/powershell/)、[AWS Cloud9](https://aws.amazon.com/cloud9/) も含みます。
- 追加したクラウド・規格の全表記に読みを付けています。`ajyu-rumashinra-ningu` は Azure Machine Learning、`o-shi-aifairusutore-ji` は OCI File Storage です。
- `ECS`、`EKS`、`ECR` は初期仕様どおり、それぞれに対応する Amazon 表記へ展開します。大文字の `GKE`、`AKS`、`OKE` などはそのままにして正式名を候補に残します。短い略称には誤打での置換を適用しません。
- `secretmanager` は Google Cloud の Secret Manager、`secretsmanager` は AWS Secrets Manager です。片方の綴りをもう片方の脱字・重複と判定しません。事業者が異なるサービスの例として `cloudshell` は AWS CloudShell、`googlecloudshell` は Google Cloud Shell に割り当てています。
- [改称・関連表記](../data/renames.tsv) は入力した旧名を残し、別の表記も候補に加えます。対応は [Amazon WorkSpaces Applications](https://aws.amazon.com/workspaces/applications/)、[AWS Quick Sight](https://aws.amazon.com/quick/quicksight/)、[AWS Quick の変更履歴](https://docs.aws.amazon.com/quick/latest/userguide/doc-history.html)、[Google の名称変更](https://docs.cloud.google.com/gemini/platform/name-changes?hl=en)、[Cloud Run functions](https://cloud.google.com/functions/docs/concepts/version-comparison)、[Oracle Autonomous AI Database](https://www.oracle.com/autonomous-database/)、[Microsoft Entra ID](https://learn.microsoft.com/en-us/entra/fundamentals/new-name) を参照しています。機能・世代・契約が同じという判断は行いません。

### 事業者・サービス名と英単語を区別する

次の例は [4社のサービス名を含む試験](../tests/services.tsv) と [英単語・別名の試験](../tests/glossary.rs) でも確認できます。

| 打鍵 | 確定 |
|---|---|
| `awsiotcoredeMQTTwotsukau.` | AWS IoT CoreでMQTTを使う。 |
| `rekognitiondegazouwokaisekisuru.` | Amazon Rekognitionで画像を解析する。 |
| `recognition` | recognition |
| `amazontranslate` | Amazon Translate |
| `translate` | translate |
| `cloudvisionapiwotsukau.` | Cloud Vision APIを使う。 |
| `ocispeechdeonseiwokaisekisuru.` | OCI Speechで音声を解析する。 |
| `oci speech transcription-job list` | oci speech transcription-job list |
| `azurecloudshelldejikkousuru.` | Azure Cloud Shellで実行する。 |

- AWS の [機械学習](https://docs.aws.amazon.com/whitepapers/latest/aws-overview/machine-learning.html) や [IoT](https://docs.aws.amazon.com/whitepapers/latest/aws-overview/internet-of-things-services.html) の表記では、`textract` から Amazon Textract に展開します。英単語 `extract` はそのまま確定でき、F6 で Amazon Textract も選べます。`AWS Chatbot` もそのまま残し、[Amazon Q Developer in chat applications](https://docs.aws.amazon.com/whitepapers/latest/aws-overview/management-governance.html) を候補に出します。
- AWS の [コンピューティング](https://docs.aws.amazon.com/whitepapers/latest/aws-overview/compute-services.html)、[ネットワーク](https://docs.aws.amazon.com/whitepapers/latest/aws-overview/networking-services.html)、[セキュリティ](https://docs.aws.amazon.com/whitepapers/latest/aws-overview/security-services.html)、[分析](https://docs.aws.amazon.com/whitepapers/latest/aws-overview/analytics.html)、[移行](https://docs.aws.amazon.com/whitepapers/latest/aws-overview/migration-services.html)、[アプリケーション統合](https://docs.aws.amazon.com/whitepapers/latest/aws-overview/application-integration.html) に加え、[IAM Access Analyzer](https://docs.aws.amazon.com/IAM/latest/UserGuide/what-is-access-analyzer.html)、[Amazon RDS Proxy](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/rds-proxy.html)、[AWS Client VPN](https://docs.aws.amazon.com/vpn/latest/clientvpn-admin/what-is.html) も対象です。
- Google Cloud の [製品一覧](https://docs.cloud.google.com/docs/product-list) と [AI サービス](https://cloud.google.com/products/ai) から Datastream、Document AI、Vision API などを収録しました。[Cloud Vision API](https://cloud.google.com/vision) と [Cloud Translation API](https://cloud.google.com/translate) は先頭の Cloud も含めて入力できます。
- OCI の [AI サービス](https://www.oracle.com/artificial-intelligence/ai-services/)、[管理サービス](https://www.oracle.com/manageability/)、[データベース](https://www.oracle.com/database/ai-native-database-26ai/) も対象です。`oci speech` は OCI Speech に変換し、[CLI でジョブを列挙するコマンド](https://docs.oracle.com/en-us/iaas/Content/speech/using/listing-jobs.htm) まで打つと原文を維持します。
- Azure では [サービス対応表](https://learn.microsoft.com/en-us/azure/architecture/aws-professional/services)、[Azure Managed Grafana](https://azure.microsoft.com/en-us/products/managed-grafana)、[Azure App Configuration](https://learn.microsoft.com/en-us/azure/azure-app-configuration/overview)、[Azure Static Web Apps](https://azure.microsoft.com/en-us/products/app-service/static) などを参照しました。`azurecloudshell`、`googlecloudshell`、`cloudshell` はそれぞれ別の製品名に展開します。

### 文章と識別子の切り分け

- `backup` は単独では AWS Backup です。小文字で `backupwotoru.` と続くと「バックアップを取る。」、`backupkarafukugensuru.` は「バックアップから復元する。」になります。明示した `AWS Backup` はこの規則で一般名詞にしません。
- `gcpdepub/subwotsukau.` は「Google CloudでPub/Subを使う。」、`pub/subtosnsnochigai` は「Pub/SubとAmazon SNSの違い」です。`githubactionsdeci/cdwokouchikusuru.` は「GitHub ActionsでCI/CDを構築する。」となり、ファイル名の `githubactionsdeci/cd.yml` は原文のままです。
- `pub/subni` は「Pub/Subに」、`pub/subnode` は英単語が続くため原文を保ちます。パスと製品名を区別できない場合は原文表示や、使い慣れた英数入力への切替を利用してください。
- 「Gitでmainにプッシュする。」は `gitdemainnipushsuru.` と打ちます。`git push origin main` はそのままです。SQL やシェルの先頭の構文を判別できるときは引数も保護します。例えば `aws dynamodb query --table-name lambda` の `lambda` は製品名に展開しません。
- [開発・運用の例](../tests/development.tsv) には `CI`、`DB`、`RPO`、`RTO`、`schema`、`column`、`snapshot`、`record` などがあります。プログラミング言語の `Go` は `godeapiwotsukuru.` で「GoでAPIを作る。」になります。同じ音で始まる `gohan` は「ご飯」、`gogono` は「午後の」です。

### 誤字補正を許可する範囲

[追加の英字キー144件](../data/cloud-typos.tsv) は AWS 50件、Google Cloud 38件、OCI 23件、Azure 33件です。サービス数と入力キー数は別に集計します。打ち間違いを自動補正してよい綴りに絞り、事業者・表示名・英字キーが辞書と一致することをビルド時に確認します。追加の読みや規格番号には適用しません。

- `eksanywhere` は Amazon EKS Anywhere、`ecsanywhere` は Amazon ECS Anywhere です。`esanywhere` は両方の脱字に該当するため入力を残します。F6 で候補を選び、そのまま `wotsukau` と続けられます。
- `biguqery` を BigQuery、`ocicomptue` を OCI Compute、`azurfeunctions` を Azure Functions に戻せます。未確定中に F8 で補正のオン・オフを切り替えられます。
- 英単語、技術用語、略称や識別子に勝手に修正を加える危険があるため、余分な1打やキーボード上で離れたキーの置換は候補に限ります。すべての未登録語やコマンドを認識できるわけではありません。

### 事業者名と関連表記の例

- AWS の `bedrockagentcore` は [Amazon Bedrock AgentCore](https://aws.amazon.com/bedrock/agentcore/)、`ssmparameterstore` は [AWS Systems Manager Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/systems-manager-parameter-store.html) です。[Amazon FSx のファイルシステム](https://aws.amazon.com/fsx/)、[Amazon WorkSpaces](https://aws.amazon.com/workspaces/desktop-as-a-service/faqs/)、[コスト関連の名称](https://aws.amazon.com/aws-cost-management/aws-cost-explorer/) も収録しました。`Amazon Connect` は保持し、[Amazon Connect Customer](https://docs.aws.amazon.com/connect/latest/adminguide/what-is-amazon-connect.html) も提示します。英語の `connect` は展開しません。
- Google Cloud の `cloudrun` は [Cloud Run](https://cloud.google.com/run) です。`googlecloudrun` では入力した事業者名を含めて Google Cloud Run と表示し、Cloud Run も選べます。Cloud Spanner、Cloud Bigtable に対しても [製品一覧](https://cloud.google.com/products) にある Spanner、Bigtable を候補に加えます。
- `objectstorage` の第1候補は Object Storage で、OCI Object Storage は次の候補です。OCI を指定した `ocidatacatalog` や `ociloganalytics` は [OCI Data Catalog](https://www.oracle.com/big-data/data-catalog/) や [OCI Log Analytics](https://www.oracle.com/manageability/logging-analytics/) に展開します。
- Azure の周辺用語では [Microsoft Entra](https://learn.microsoft.com/en-us/entra/fundamentals/whatis) と Microsoft Entra ID、[Microsoft Entra Domain Services](https://learn.microsoft.com/en-us/entra/identity/domain-services/overview) を分けています。`azurevpngateway` は [Azure VPN Gateway](https://learn.microsoft.com/en-us/azure/vpn-gateway/vpn-gateway-about-vpngateways) です。

## 情報工学

[cs-doc の固定版](https://github.com/tsuji-tomonori/cs-doc/tree/29ef1cb879fbea69dbc4bf06d0e786517d7b708a) から序章・第1〜9章・付録の本文と用語ファイル、計23ファイルにある用語の見出しを採用しました。重複を除いた [958見出しと章番号・読み](../data/cs-doc.tsv) を収録しています。見出し指定のない本文中の全単語は対象外です。[関連用語700件](../data/related.tsv) は分野別に独自に追加した表記と読みで、章番号は参照分野です。文や説明の転記はありません。

| 打鍵 | 候補・表示 |
|---|---|
| `chuumonkakuninai` | 注文確認AI |
| `2shinsuuto16shinsuu` | 2進数と16進数 |
| `chuushoukoubungiwotsukuru.` | 抽象構文木を作る。 |
| `habayuusenntannsaku` | 幅優先探索 |
| `fukusouseigyo` | 輻輳制御 |
| `koubaikoukahou` | 勾配降下法 |
| `kakansokusei` | 可観測性 |
| `kankyoukouchiku` | 環境構築 |
| `hyoujunshiyou` | 標準仕様 |

ローカルの cs-doc チェックアウトと照合するには `python3 tools/check_cs_doc.py /path/to/cs-doc` を実行します。見出し・章の差分があれば終了コード1と差分を返します。更新で増えた見出しには読みを追加し、消えた用語を関連語として残すかを判断します。読みは打継用に付けたもので、同音語は候補選択が必要なことがあります。単独の `AS`、`as`、`AND`、`and`、`Key`、`value` などは大文字小文字を保ちます。

## 国際規格・通信規約・文字コード

[standards.tsv](../data/standards.tsv) は情報工学で参照する規格・仕様・プロトコル・文書番号・関連指針・慣用表記の262件を扱います。各仕様の原文、法令の全文、国際条約の解釈や適合性の判定は扱いません。RFC には旧文書や標準以外の文書も含まれます。[RFC Editor の索引](https://www.rfc-editor.org/rfc-index/) で個別の状態を確認できます。

| 出典 ID | 確認先と対象例 |
|---|---|
| iec | [IEC 80000-13:2025](https://webstore.iec.ch/en/publication/87379) の文書番号。情報科学と技術で用いる量と単位 |
| iso | [ISO 8601](https://www.iso.org/iso-8601-date-and-time-format.html)、[ISO/IEC 27001](https://www.iso.org/standard/27001)、[ISO/IEC 42001](https://www.iso.org/standard/42001)、[ISO 3166](https://www.iso.org/iso-3166-country-codes.html) など |
| ieee、itu | [IEEE 754](https://standards.ieee.org/ieee/754/6210/)、[IEEE 802.11](https://www.ieee802.org/11/)、[ITU-T 勧告](https://www.itu.int/rec/T-REC/en) |
| ietf | [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html)、[RFC 8259](https://www.rfc-editor.org/info/rfc8259/)、[RFC 8446](https://www.rfc-editor.org/info/rfc8446/) など |
| unicode、iana、jis | [Unicode](https://www.unicode.org/reports/)、[IANA 文字集合](https://www.iana.org/assignments/character-sets/)、[JIS 検索](https://www.jisc.go.jp/app/jis/general/GnrJISSearch.html) |
| w3c、whatwg、ecma | [W3C](https://www.w3.org/TR/)、[WCAG 2.2](https://www.w3.org/TR/WCAG22/)、[WHATWG](https://spec.whatwg.org/)、[ECMA-262](https://ecma-international.org/publications-and-standards/standards/ecma-262/) |
| oasis、oidf、openapi | [OASIS](https://www.oasis-open.org/standards/)、[OpenID Connect Core 1.0](https://openid.net/specs/openid-connect-core-1_0.html)、[OpenAPI Specification](https://spec.openapis.org/oas/) |
| nist、pci | [NIST CSF](https://www.nist.gov/cyberframework)、[NIST SP 800-53](https://csrc.nist.gov/pubs/sp/800/53/r5/upd1/final)、[FIPS 180-4 の表記](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)、[PCI DSS v4.0.1](https://blog.pcisecuritystandards.org/just-published-pci-dss-v4-0-1) など。米国の指針や業界規格も関連語として扱います |

`iso27001` → ISO/IEC 27001、`iso27001:2013` → ISO/IEC 27001:2013、`rfc9110woyomu` → RFC 9110を読む、`ieee80211ax` → IEEE 802.11ax。`aiesuo-aii-shi-27001wotsukau` で「ISO/IEC 27001を使う」、`a-ruefushi-9110woyomu` で「RFC 9110を読む」にも変換できます。`iso 27002:2022` は [ISO/IEC 27002:2022](https://www.iso.org/standard/75652.html)、`sha256` は SHA-256 です。未登録の `iso27001:2099`、`rfc999999`、ファイルパス `HTTP/3/test` は保持します。

### 入力した単位を維持する

[SI 接頭語](https://www.bipm.org/en/measurement-units/si-prefixes/) と [2進接頭語](https://physics.nist.gov/cuu/Units/binary.html) に対応する読みを区別します。例えば `kirobaito` → キロバイト、`kibibaito` → キビバイトです。1 kB は1,000バイト、1 KiB は1,024バイトです。

数値に付く単位は元の数字、空白、大文字と小文字を保持します。単位の換算や規格適合性の判定は行いません。日常的な表記や慣用表記も対象にしています。

| 入力 | 確定 |
|---|---|
| `1GiBto1GBnochigai` | 1GiBと1GBの違い |
| `10 GBnomemori` | 10 GBのメモリ |
| `memoriwo8GBkara16GBnifuyasu.` | メモリを8GBから16GBに増やす。 |
| `3.5GHznoCPU` | 3.5GHzのCPU |
| `10Gbit/snokaisen` | 10Gbit/sの回線 |

## 一般語

[固定した Mozc の辞書](https://github.com/google/mozc/tree/83e3c2bc7dd937cdfaeefc12dffce68a1e4a58bb/src/data/dictionary_oss) に対し、[抽出処理](../tools/mozc_lexicon.py) で品詞、読みの長さ、コスト、文字種、除外規則を適用し、1読みにつき最大5表記を残しています。32,699読み、37,232候補です。語彙には [Mozc・IPAdic・沖縄辞書の利用条件](../data/mozc/LICENSE) が適用されます。バイナリにも `NOTICES/Mozc-LICENSE.txt` を同梱します。

ビルドには [抽出済み TSV](../data/mozc/general.tsv) を使用します。Mozc のインストール、サービスへの接続、辞書のダウンロードは不要です。再抽出の検証は別途用意した固定版のソースに対して行います。元ファイルを [ハッシュ一覧](../data/mozc/source.sha256) で確認し、通常は出力を上書きせずに照合します。

```sh
python3 tools/mozc_lexicon.py /path/to/mozc
```

## 更新時の確認

1. 事業者または規格団体の表記を確認し、TSV の版・出典 ID・表記・読み・別名を更新します。空白なしの英字キーは自動生成します。新しい別名を誤打補正に使うかは語ごとに検討し、略称や他社の正式名と衝突させません。改称前後の名称は両方登録します。
2. `cargo test --locked --offline --workspace --all-targets` を実行します。見出し・略称・読み・文中での再変換を確認できます。社内用語を分離する方法は [設計書](architecture.md#辞書の更新と分離) にあります。
3. `cargo run --locked --offline --release --example evaluate -- --verbose` で自動変換と、候補を選択すれば直せる例を分けて確認します。辞書更新後はパッケージも再作成します。入力中にウェブサイトへ問い合わせて追従する仕組みはありません。

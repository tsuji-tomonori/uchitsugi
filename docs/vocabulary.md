# 辞書の範囲と手入れ

打継は、サービスの表示名、略称、読み、コードで使う識別子を区別します。辞書を更新するのはビルド時です。入力中の外部照会、本文の記録、利用者ごとの入力からの自動学習は行いません。

## クラウド

同梱の [76語](../reference/terms.json) と [AWS の追加語](../data/aws.json) のうち AWS 関連の61表示には、[個別の確認先と長い名称](../data/aws-sources.tsv) を付けています。例えば [Amazon S3](https://docs.aws.amazon.com/AmazonS3/latest/userguide/Welcome.html) と長い名称 Amazon Simple Storage Service を保持し、`s3:GetObject` や `s3://demo/path` は原文のままにします。追加のカタカナ読みは [readings.tsv](../data/readings.tsv) にあります。

[cloud.tsv](../data/cloud.tsv) には次の217表記を追加しています。内訳にはブランド名、機能名、事業者を添えた表記、略称や旧称も含みます。各社のサービスの総数を表すものではありません。

| 出典 ID | 表記数 | 主な確認先 | 入力例 |
|---|---:|---|---|
| aws | 55 | [AWS 製品一覧](https://aws.amazon.com/products/)、[SageMaker](https://aws.amazon.com/sagemaker/)、[AWS Secrets Manager](https://aws.amazon.com/secrets-manager/) | `sagemakerai` → Amazon SageMaker AI |
| google | 58 | [Google Cloud 製品](https://cloud.google.com/products)、[Secret Manager](https://cloud.google.com/secret-manager/docs/overview) | `gcp` → Google Cloud、`pubsub` → Pub/Sub |
| oci | 43 | [Oracle Cloud](https://www.oracle.com/cloud/)、[Kubernetes Engine](https://www.oracle.com/cloud/cloud-native/kubernetes-engine/)、[Object Storage](https://www.oracle.com/cloud/storage/object-storage/)、[Registry](https://docs.oracle.com/en-us/iaas/Content/Registry/Concepts/registryoverview.htm) | `oke` → OCI Kubernetes Engine |
| azure | 61 | [Azure ドキュメント](https://learn.microsoft.com/en-us/azure/)、[Microsoft Foundry](https://learn.microsoft.com/en-us/azure/ai-foundry/what-is-azure-ai-foundry) | `aks` → Azure Kubernetes Service |

- 追加したクラウド・規格の全表記に読みを付けています。`ajyu-rumashinra-ningu` は Azure Machine Learning、`o-shi-aifairusutore-ji` は OCI File Storage です。
- `ECS`、`EKS`、`ECR` は初期仕様どおり、それぞれに対応する Amazon 表記へ展開します。大文字の `GKE`、`AKS`、`OKE` などはそのままにして正式名を候補に残します。短い略称には誤打での置換を適用しません。
- `secretmanager` は Google Cloud の Secret Manager、`secretsmanager` は AWS Secrets Manager です。片方の綴りをもう片方の脱字・重複と判定しません。事業者が異なるサービスの例として `cloudshell` は AWS CloudShell、`googlecloudshell` は Google Cloud Shell に割り当てています。
- [改称・関連表記](../data/renames.tsv) は入力した旧名を残し、別の表記も候補に加えます。対応は [Amazon WorkSpaces Applications](https://aws.amazon.com/workspaces/applications/)、[AWS Quick Sight](https://aws.amazon.com/quick/quicksight/)、[AWS Quick の変更履歴](https://docs.aws.amazon.com/quick/latest/userguide/doc-history.html)、[Google の名称変更](https://docs.cloud.google.com/gemini/platform/name-changes?hl=en)、[Cloud Run functions](https://cloud.google.com/functions/docs/concepts/version-comparison)、[Oracle Autonomous AI Database](https://www.oracle.com/autonomous-database/)、[Microsoft Entra ID](https://learn.microsoft.com/en-us/entra/fundamentals/new-name) を参照しています。機能・世代・契約が同じという判断は行いません。

## 情報工学

[cs-doc の固定版](https://github.com/tsuji-tomonori/cs-doc/tree/29ef1cb879fbea69dbc4bf06d0e786517d7b708a) から序章・第1〜9章・付録の本文と用語ファイル、計23ファイルにある用語の見出しを採用しました。重複を除いた [958見出しと章番号・読み](../data/cs-doc.tsv) を収録しています。見出し指定のない本文中の全単語は対象外です。[関連用語607件](../data/related.tsv) は分野別に独自に追加した表記と読みで、章番号は参照分野です。文や説明の転記はありません。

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

[standards.tsv](../data/standards.tsv) は情報工学で参照する規格・仕様・プロトコル・文書番号・慣用表記の244件を扱います。各仕様の原文、法令の全文、国際条約の解釈や適合性の判定は扱いません。RFC には旧文書や標準以外の文書も含まれます。[RFC Editor の索引](https://www.rfc-editor.org/rfc-index/) で個別の状態を確認できます。

| 出典 ID | 確認先と対象例 |
|---|---|
| iso | [ISO 8601](https://www.iso.org/iso-8601-date-and-time-format.html)、[ISO/IEC 27001](https://www.iso.org/standard/27001)、[ISO/IEC 42001](https://www.iso.org/standard/42001)、[ISO 3166](https://www.iso.org/iso-3166-country-codes.html) など |
| ieee、itu | [IEEE 754](https://standards.ieee.org/ieee/754/6210/)、[IEEE 802.11](https://www.ieee802.org/11/)、[ITU-T 勧告](https://www.itu.int/rec/T-REC/en) |
| ietf | [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html)、[RFC 8259](https://www.rfc-editor.org/info/rfc8259/)、[RFC 8446](https://www.rfc-editor.org/info/rfc8446/) など |
| unicode、iana、jis | [Unicode](https://www.unicode.org/reports/)、[IANA 文字集合](https://www.iana.org/assignments/character-sets/)、[JIS 検索](https://www.jisc.go.jp/app/jis/general/GnrJISSearch.html) |
| w3c、whatwg、ecma | [W3C](https://www.w3.org/TR/)、[WCAG 2.2](https://www.w3.org/TR/WCAG22/)、[WHATWG](https://spec.whatwg.org/)、[ECMA-262](https://ecma-international.org/publications-and-standards/standards/ecma-262/) |
| oasis、oidf、openapi | [OASIS](https://www.oasis-open.org/standards/)、[OpenID Connect Core 1.0](https://openid.net/specs/openid-connect-core-1_0.html)、[OpenAPI Specification](https://spec.openapis.org/oas/) |

`iso27001` → ISO/IEC 27001、`iso27001:2013` → ISO/IEC 27001:2013、`rfc9110woyomu` → RFC 9110を読む、`ieee80211ax` → IEEE 802.11ax。`aiesuo-aii-shi-27001wotsukau` で「ISO/IEC 27001を使う」、`a-ruefushi-9110woyomu` で「RFC 9110を読む」にも変換できます。未登録の `iso27001:2099`、`rfc999999`、ファイルパス `HTTP/3/test` は保持します。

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

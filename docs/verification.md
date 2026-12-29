# 打継 0.2.0 プレビューの検証記録

2026年12月30日。**同梱の確定結果68/68、元の正式表記76/76、追加例72/72、生活・業務60/60、技術文80/80、AWS の読みを含む文と保護文字列60/60** が第1候補で一致しました。別に残している60例は57/60、日本語比較用の40例は38/40です。詳しい導入方法は [使い方](native.md)、旧試作との比較は [第1段階の記録](report.md) にあります。

すべて合成したデータです。実際の利用者の打鍵や本文は収集していません。各表に共通する語や表記揺れがあるので、全表を足して一つの精度にはしません。変更後の測定値は回帰試験の結果です。

## 変換と誤補正

[評価用プログラム](../examples/evaluate.rs) で ASCII を1打ずつ渡し、Enter での確定内容を大小文字・空白・記号も含めて比較します。上位3候補は第1候補の一致に加えて、先頭文節の3番目までを選び、残りの文節を維持すると期待文に一致する場合を含みます。

| 試験 | 第1候補 | 補足 |
|---|---:|---|
| [同梱ケース](../tests/cases.json) | 68/68 | 文章・コード・シェルの指定あり。元の試作では文章52/59、残り9件は未判定 |
| [原辞書](../reference/terms.json) | 76/76 | 正式表記をそのまま入力。助詞付き・別名・短縮も含む別集計は844/844 |
| [AWS の確認先](../data/aws-sources.tsv) | 156/156 | 61表示と長い名称17件の原表記・小文字。別途、長い名称の空白なし単体と文中も34/34 |
| 原辞書と追加 AWS の読み | 427/427ずつ | 単独と「を使う」付きの両方。うち AWS 関連は各367/367。読みから機械生成したローマ字を使用 |
| [その他の技術名](../data/technical.tsv) | 77/77 | 入力した表記を維持 |
| 4社のクラウド306表記と規格など262表記 | 18,006/18,006 | [表記、別名、読みの展開と文中の試験](../src/catalog.rs) |
| [cs-doc](../data/cs-doc.tsv) の958見出し | 10,272/10,340 | 残る68通りも候補あり |
| [関連用語](../data/related.tsv) の700語 | 6,834/6,878 | 残る44通りも候補あり |

正しい英字キーを辞書の想定表記に直したとき、意図しない別語への変更は **元の用語・追加技術語で0/422、追加のクラウド・規格で0/1,436** でした。各キーを重複排除してから確認しています。短い語や別事業者の名前は実際に競合します。例えば `secretmanager` は Secret Manager、`secretsmanager` は AWS Secrets Manager を優先します。正しい表記と判断できた `atena`、`openai`、`secretmanager` は誤打の母数から外します。未知の識別子も含む誤補正率が0.1%未満という保証はありません。

### 読みと文章の試験

- [業務・日常文](../tests/workday.tsv) は日本語20/20、業務文20/20、混在文10/10、英文10/10。
- [技術文](../tests/engineering.tsv) は [初回](https://github.com/tsuji-tomonori/uchitsugi/commit/4865486) のエンジンで72/80。語彙と文脈判定の改善後は AWS、Google Cloud、OCI、Azure、情報工学、規格、英文、コマンドがそれぞれ10/10。
- [AWS の読みと保護文字列](../tests/operations.tsv) は [調整前](https://github.com/tsuji-tomonori/uchitsugi/commit/f013488) で55/60。AWS の読みから始める文は18/20、コードは7/10。SPEECH-610、618、CODE-604、605、609 が不一致でした。長音・拗音の別読みを補い、関数宣言の `main` と JSON の値を保護しました。改善後は文20/20、改変はコード0/10、URL・URI 0/10、識別子0/10、コマンド0/10です。すべて文章モードで測っています。
- [別集計の60例](../tests/validation.tsv) は通常の日本語9/10、英文10/10、混在文10/10、読み10/10、技術文10/10、誤打8/10。上位3候補は全体で59/60です。

| 不一致 ID | 第1候補と対処 |
|---|---|
| JP-208 | 「昨日書いておこいたメモを探しています。」。`kaiteokoita` の余分な `ko` は自動削除しません。`kaiteoita` で「書いておいた」になります |
| TYPO-203 | `lambxdaのログ`。先頭文節の候補に AWS Lambda があります |
| TYPO-209 | `quiknt`。Quint は選択候補です |

### 技術語の誤打

左が自動確定の完全一致、右が上位3候補です。6文字以上を中心にした元の53語と [4社の追加103キー](../data/cloud-typos.tsv) を分けています。変異は位置ごとに決めた文字で作り、同じ語・種類内の重複を除きます。同じ打鍵から複数の正解が生じる場合は正解ごとに数えます。

| 1打の変更 | 元の53語 第1候補 | 上位3候補 | 追加103キー 第1候補 | 上位3候補 |
|---|---:|---:|---:|---:|
| 脱字 | 540/543 | 543/543 | 1,291/1,295 | 1,295/1,295 |
| 前後の入れ替え | 493/493 | 493/493 | 1,192/1,192 | 1,192/1,192 |
| 重複 | 544/546 | 546/546 | 1,295/1,295 | 1,295/1,295 |
| 同じ段の隣接キー | 552/553 | 553/553 | 1,318/1,319 | 1,319/1,319 |
| 余分な異なる文字 | 0/553 | 553/553 | 0/1,319 | 1,319/1,319 |
| 離れたキー | 0/553 | 553/553 | 0/1,319 | 1,319/1,319 |

余分な文字や遠いキーの置換は原文を優先します。`esanywhere` には Amazon ECS Anywhere と Amazon EKS Anywhere の両方を提示します。F6 で選択、F7 で固定解除、F8 で誤字補正切替、F10 で原文表示ができます。

## Mozc との比較

[同じ40文](../tests/japanese.tsv) を使った [初回の比較](https://github.com/tsuji-tomonori/uchitsugi/actions/runs/52546029834) では、打継の第1候補は27/40、Mozc は37/40でした。[辞書と変換を調整した後の再比較](https://github.com/tsuji-tomonori/uchitsugi/actions/runs/52548557160) では以下の結果です。

| 例 | 打継 | Mozc |
|---|---:|---:|
| 日常文 | 15/16 | 13/16 |
| 業務文 | 11/12 | 12/12 |
| 情報工学 | 12/12 | 12/12 |
| 合計 | 38/40 | 37/40 |

打継はローマ字から、[固定版 Mozc](https://github.com/google/mozc/tree/83e3c2bc7dd937cdfaeefc12dffce68a1e4a58bb) は対応する読みから `converter_main` で変換しています。打継の JP-405 は「子ども」と「子供」、WORK-409 は「いちど」と「一度」の違いで、どちらも候補を1回選べば一致します。データを調整に使用しているため、実際の利用での優劣は判断できません。配布版は抽出済みの一般語辞書を使用し、Mozc の実行プロセスを必要としません。

## 編集操作と OS 連携

[未確定入力](../tests/composition.rs) と [文中編集](../tests/editing.rs) は K01〜K08 を分けて検査します。各打鍵で元のキー列を保持し、1打削除、固定した候補、原文との往復、選択置換と取消、遅延応答、二重 Enter、保護欄、貼り付けと長文を確認しました。別実装の ASCII バッファと比較する4,000操作の試験も含みます。OS 側で選択範囲を引き継げない場合はキーをアプリに返します。

- [Windows Server 2025 x64 の試験](https://github.com/tsuji-tomonori/uchitsugi/actions/runs/52565061975/job/162642020429) ではインストーラーを2回実行しています。TSF でプロファイルを選択し、標準 RichEdit とテスト用ストア、WPF TextBox、RichTextBox に合成キーを送って、入力位置・訂正・候補・確定・取消を確認しました。WPF の PasswordBox、パスワード指定の TextBox に編集はありませんでした。ユーザー単位の有効化と無効化をそれぞれ2回照合し、アンインストール後の COM・プロファイル登録が消えたことを確認しました。使用中の DLL は再起動後の削除予約までを確認し、再起動後の実ファイルは未確認です。
- [Apple Silicon 上の macOS 15 の試験](https://github.com/tsuji-tomonori/uchitsugi/actions/runs/52554114496/job/162603850950) では、AppKit の NSTextView の編集、候補の表示と位置、TIS 登録、インストールした IMKServer の起動、再導入、無効状態、削除を確認しました。有効化要求の戻り値が成功でも有効状態がオフのままで、入力メニューの自動選択試験は実施できませんでした。
- [Intel 上の macOS 15 の試験](https://github.com/tsuji-tomonori/uchitsugi/actions/runs/52565061975/job/162642021035) では上記に加え、WKWebView の実際の入力欄で未確定表示・候補の固定と解除・変換イベント・確定・取消を確認しました。ローカルの試験ページから選択範囲とイベントの状態を読み取り、入力はネイティブのテキスト API から行いました。Safari アプリへの IMK 配送と実際の保護状態の検出は未確認です。こちらでも入力メニューへの手動追加が必要でした。
- [ブラウザ体験版の試験](https://github.com/tsuji-tomonori/uchitsugi/actions/runs/52565061975/job/162642020996) は外部インポートのない WebAssembly で元の68例と体験用20例を確認しています。20例とも画面での選択、入力、確定と見本の照合を通しました。Ubuntu 24.04、Chrome 158、幅360と1,120ピクセルでオフラインの入力・候補選択・再生・取消と画面の幅を確認しました。OS 接続確認欄のイベントはこの試験では合成しています。

### 表示遅延

[共通エンジン](../examples/evaluate.rs) の release ビルドと [試験画面](../tests/ScreenLatency.java) を WSL2 の Ubuntu 22.04 x86_64、Core i7-12700H、Rust 1.88.0、JDK 21 で測りました。打鍵列は短文 `lambdades3nifairuwohozonsuru` と長文 `lambdadedynamodbkarade-tawoshutokushi,cloudwatchniroguwoshutsuryokusuru.` です。初回1打はエンジンの辞書初期化込みで4.375 ms、起動・初期化後の Swing で48.14 ms でした。

| 測定区間 | 反復 | p50 | p95 | p99 |
|---|---|---:|---:|---:|
| Rust の1打の処理 | 28打 × 100 | 7.02 µs | 15.24 µs | 44.00 µs |
| 同上 | 72打 × 100 | 15.32 µs | 36.90 µs | 102.26 µs |
| 同上、反復した長文 | 600打 × 5 | 103.64 µs | 237.14 µs | 427.66 µs |
| 同上、反復した長文 | 1,320打 × 2 | 273.50 µs | 728.51 µs | 1,130.38 µs |
| Swing の CLI 往復・960×740 全画面描画 | 28打 × 10 | 5.86 ms | 12.23 ms | 16.55 ms |
| 同上 | 72打 × 5 | 4.23 ms | 11.64 ms | 15.85 ms |
| 擬似端末 | 28打 × 10 | 0.59 ms | 0.97 ms | 1.23 ms |
| 同上 | 72打 × 5 | 0.72 ms | 1.02 ms | 1.31 ms |
| Windows Server 2025 x64 の TSF から RichEdit の更新 | 28打 × 20 | 2.403 ms | 3.393 ms | 7.139 ms |
| macOS 15 Intel の AppKit からビットマップ描画 | 28打 × 20 | 2.285 ms | 4.723 ms | 9.122 ms |
| macOS 15 Apple Silicon の AppKit からビットマップ描画 | 28打 × 20 | 0.834 ms | 2.822 ms | 5.306 ms |

OS 別の値は上記リンク先の GitHub ホストで測ったものです。Windows、Intel Mac、ブラウザは [3dba714](https://github.com/tsuji-tomonori/uchitsugi/actions/runs/52565061975) で測定し、Apple Silicon の AppKit は前の版で測定しました。Mac の計測では IMK のプロセス間通信を通していません。Windows と Mac の双方でディスプレイに表示されるまでの時間は未測定です。実利用時に p95 が20 ms 以内という目標の確認は残っています。

## オフラインと配布物

- [Linux の隔離試験](../examples/offline.rs) では、初期化前からファイルの読み書き・ネットワーク・子プロセス起動などを許さない環境で、同梱68件、追加6件、候補拒否・取消・保護欄を通しました。[通信制限下のホスト試験](../tests/offline_hosts.c) は CLI、C ABI、擬似端末のソケット呼び出しを禁止し、Swing と子プロセスにはソケットが使えない環境を与えました。Chrome の体験ページで外部リクエストは0件でした。
- 本体に自動更新、遠隔測定、個人学習、本文ログはありません。入力先のアプリやシェルの履歴、OS のクラッシュ記録、IME やアプリ全体の通信・ディスク書き込みは別途確認が必要です。**機密情報は普段の英数入力に戻してから**入力してください。
- [ソースアーカイブの生成](../tools/package.py) では公開用ファイルを選別し、Cargo の依存ソースを同梱します。空の Cargo キャッシュからネットワークを使わずに展開先でテストし、SBOM の再生成結果も照合します。ローカルの組織辞書を使った合成例では別ビルドでの変換と、既存の ECS に重なる別名の拒否を確認しました。
- [CycloneDX 1.6](https://github.com/CycloneDX/specification/blob/55343ba19dee1785acf1ce9191540d5fd7b590db/schema/bom-1.6.schema.json) の `uchitsugi.cdx.json` はワークスペースの2パッケージ、ビルド・試験を含む外部の Rust 依存17件、公開辞書など16ファイルを対象としています。[生成処理](../tools/sbom.py) と [照合試験](../tests/sbom.py) で依存関係、ライセンス情報、ハッシュ、スキーマを確認しました。組織辞書、OS、ビルドツールや SDK は対象外です。
- ソース ZIP ではプロジェクト直下に SBOM があります。Windows はインストール先の `NOTICES`、Mac は `~/Library/Input Methods/Uchitsugi.app/Contents/Resources/NOTICES`、体験版は HTML と同じ階層の `NOTICES` に SBOM と第三者のライセンス表記を同梱します。

## 再現手順

リポジトリを取得した場合は、最初にビルド用端末で `cargo fetch --locked` を行います。依存入り ZIP を展開した場合は不要です。手元での導入と試験画面は [README](../README.md) にあります。

```sh
node tests/baseline.mjs
cargo test --locked --offline --workspace --all-targets
cargo test --locked --offline -p uchitsugi --test cases -- --nocapture --test-threads=1
cargo test --locked --offline -p uchitsugi --lib -- --nocapture
cargo run --locked --offline --release --example evaluate -- --check --verbose
python3 tools/verify.py --bench
python3 tools/package.py --verify
```

- 一括検証の実施環境では上の `tools/verify.py` に `--windows-gnu --mozc-source /path/to/mozc` を付けます。Linux x86_64、C11/C++17、JDK 17 以上、Rust 1.85 以上、Python 3.11 以上、Node.js、Windows GNU ターゲット、llvm-nm、固定した Mozc のソースを使います。辞書の照合と Mozc 本体のビルドは [Dictionary sources](../.github/workflows/dictionaries.yml) で再現できます。
- SBOM のスキーマ検査だけを再現するには `python3 tools/notices.py` の後に、jsonschema が利用できる環境で `python3 tests/sbom.py /path/to/bom-1.6.schema.json` を実行します。上記リンクのスキーマの SHA-256 を検査します。
- ネイティブ版のビルド、入力ソースの登録試験、オフライン体験版の Chrome 試験は [Desktop](../.github/workflows/desktop.yml) にあります。Mac 版の [ディスクイメージ試験](../native/macos/test-image.sh) は読み取り専用で開いた DMG 上で、両方のアーキテクチャ、署名の整合性、使い方と試験画面の同一性を検査します。別の CPU の Mac で同じ DMG をダウンロードして、再び登録・起動・削除を試します。自動登録・削除の試験は個人の環境では行いません。

## 今後の課題

1. **日常のアプリで試す。** Windows 11 と macOS の通常ログインで新規導入、選択、再開、無効化、復旧、削除、再起動後の残存を確認します。メモ帳・テキストエディット、ブラウザ、VS Code、統合ターミナル、WSL で [確認表](native.md#実機試験の順序) を埋めます。入力欄の種別を通知しないアプリを特定し、処理の除外や原文の維持を確認します。
2. **誤補正を抑えたまま精度を測る。** 調整に使わない文を継続して確保し、同音語、入力中の一時的な揺れ、余分なキーを評価します。用語の改称は根拠を確認して候補に残します。クラウド4社の全製品や国際規格のすべては網羅していません。
3. **実用環境の遅延と通信を検証する。** 長い未確定文の再計算と初回描画を短縮し、低負荷時と高負荷時に各アプリへの表示を測ります。OS 上の補助プロセス、異常終了時のファイル操作、保護欄・端末での動作も合成データで確認します。
4. **配布の準備を整える。** Windows の発行元署名、Mac の Developer ID 署名・公証、利用条件と再配布権限の最終確認、配布方法と更新・復旧手順の実機検証が残ります。現段階は評価用プレビューです。

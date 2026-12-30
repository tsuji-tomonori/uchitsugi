# 打継（うちつぎ） | Uchitsugi IME

Windows と macOS の入力ソースとして選ぶと、半角英数の打鍵を1打ずつ日本語・英語・技術用語に変換します。変換処理と辞書は端末内で完結します。単語の区切りの空白や、変換を始める Space は不要です。

```text
lambdades3nifairuwohozonsuru     → AWS LambdaでAmazon S3にファイルを保存する
gcpdebigquerywotsukau.           → Google CloudでBigQueryを使う。
azurefunctionsdecosmosdbwotsukau → Azure FunctionsでAzure Cosmos DBを使う
ociobjectstoragenifairuwohozonsuru → OCI Object Storageにファイルを保存する
chuushoukoubungiwotsukuru.       → 抽象構文木を作る。
iso27001noninshouwoshutokusuru.  → ISO/IEC 27001の認証を取得する。
mainburanchinima-jisuru.         → mainブランチにマージする。
1GiBto1GBnochigai                → 1GiBと1GBの違い
dai3shoudai2setsu                → 第3章第2節
ec2wo2daikidousuru.              → Amazon EC2を2台起動する。
iamrolewosakuseisuru.            → IAMロールを作成する。
lambdanofunctionwotsukurou.      → AWS Lambdaの関数を作ろう。
DynamoDBnoindexwotsuikasuru.     → Amazon DynamoDBのインデックスを追加する。
githubactionsdeciwojikkousuru.   → GitHub ActionsでCIを実行する。
```

## インストールなしで試す

1. GitHub にログインし、[Desktop のビルド一覧](https://github.com/tsuji-tomonori/uchitsugi/actions/workflows/desktop.yml) で目的の版の成功した実行を選びます。**Artifacts** の **Uchitsugi-Browser-offline** をダウンロードします。
2. ZIP を展開し、[チェックサム](docs/native.md#最初に確認すること) を確認します。ネットワークを切っても使えます。`Uchitsugi.html` を WebAssembly 対応のブラウザで開きます。
3. 「ブラウザ内で体験」で「AWS と助詞」を選び、「1打ずつ再生」を押すと `lambdade` が「AWS Lambdaで」に変わります。Enter で確定します。英数入力にして自分で打つことも、文節と候補をクリックして固定することもできます。4社のクラウド、情報工学、規格、誤字補正など20例を収録しています。

この画面の中だけで共通の Rust エンジンが動きます。終了はタブを閉じるだけです。入力ソースの設定は変わりません。ほかのアプリで使うには次の手順で IME を導入します。

## IME を入れる・使う・やめる

**0.2.0 プレビュー**。GitHub にログインし、[Desktop のビルド一覧](https://github.com/tsuji-tomonori/uchitsugi/actions/workflows/desktop.yml) で対象のコミットを選び、成功したジョブの **Artifacts** からお使いの OS の ZIP をダウンロードします。ZIP を展開し、[チェックサムと導入手順](docs/native.md) を確認してください。ダウンロード後、変換にインターネット接続は不要です。

| 操作 | Windows 11 x64 | macOS 13 以降、Intel・Apple Silicon |
|---|---|---|
| 入手 | `Uchitsugi-Windows-x64` | `Uchitsugi-macOS-universal` |
| 導入 | 日本語を追加しておき、`Uchitsugi-Setup-x64.exe` を実行。管理者権限が必要 | `Uchitsugi-macOS-universal.dmg` 内の「打継セットアップ」を開き「インストール・更新」 |
| 登録の確認 | スタート → Uchitsugi → 打継の登録状態 | 「打継セットアップ」をもう一度開き、上部の状態を確認して「キャンセル」 |
| 選択 | Windows + Space から「打継 (Uchitsugi)」 | 入力メニューの「打継」。必要ならシステム設定 → キーボード → テキスト入力 → 編集 → ＋ → 日本語 から追加 |
| 一時停止 | Windows + Space で Microsoft IME などに戻す | 入力メニューで他の入力ソースに戻す |
| 無効化 | スタート → Uchitsugi → 打継を無効にする | 同じセットアップの「無効にする」。必要なら入力ソース設定で外す |
| 削除 | 元の IME に戻して、設定 → アプリ → インストールされているアプリ → 打継 → アンインストール | 元の入力ソースに戻して、同じセットアップの「アンインストール」 |

普段の入力ソースを残し、試験用の文書で動作を確認してください。Windows の発行元署名と macOS の Developer ID 署名・公証は未実施です。OS の保護機構を無効にする手順は不要です。配布物を確認できない場合は実行を控え、[ソースからのビルド](docs/native.md#ソースから作る)を利用してください。

Mac の試験環境では登録後も「無効」のままでした。この場合は上の手動追加を行ってください。Windows の自動試験には Windows Server 2025 x64 を使用しました。Windows 11 の実機と、Mac の通常ログインでの入力メニュー選択は [確認が残っています](docs/verification.md#今後の課題)。

1. 対応する通常の文章欄で `lambda` と打ち、「AWS Lambda」になることを確認します。そのまま `des3ni` を打つと「AWS LambdaでAmazon S3に」と続きます。
2. Backspace で元の1打を戻せます。**Enter で確定、Esc で取消**。次の Enter はアプリに届き、送信や改行になる場合があります。
3. 未確定中は F6 でカーソル左の文節の候補を順に選んで固定、F7 で解除します。候補の表示位置を取得できる場合は、F6 を押すと選んだ表記と次の候補も表示します。F8 は誤字補正、F9 は短縮名、F10 は原文表示の切替です。Mac の設定によっては fn も押します。

導入後は Windows の「スタート → Uchitsugi → 打継の動作確認」、Mac の DMG 内の「打継の動作確認.html」でも確定結果を照合できます。元の入力方式に戻すときは、先に Enter または Esc で未確定の入力を終えてください。

パスワードや秘密情報、コードを入力する前には普段の英数入力に戻してください。F10 では未確定の原文を保持します。入力欄の種別や保護状態を正しく通知しないアプリがあります。既定で一部の端末アプリを除外しています。[アプリの除外・トラブル対応・実機確認の範囲](docs/native.md) も参照してください。

## 用語の範囲

- AWS、Google Cloud、Oracle Cloud Infrastructure（OCI）、Microsoft Azure の製品名・略称・旧名。[4社の追加辞書](data/cloud.tsv) に448表記を収録しています。`ECS`、`EKS`、`ECR` は別々に扱い、`AWS CloudFront` のブランドの変更は候補選択に委ねます。[サービス名、英文とコマンドの例](tests/services.tsv) で `amazontranslate` と `translate` の違いなどを確認できます。
- 英語の技術名詞を日本語の文に混ぜて打てます。例えば `role` や `iamRole` は単独なら原文を保ち、`iamrolewo` まで続けると「IAMロールを」になります。[混在文の例](tests/mixed.tsv) には `object`、`instance`、`branch`、`repository` などもあります。[開発・データベースの例](tests/development.tsv) では `schema`、`index`、`CI/CD` などと、入力どおりに残す SQL やコマンドを比べられます。
- [cs-doc](https://github.com/tsuji-tomonori/cs-doc/tree/29ef1cb879fbea69dbc4bf06d0e786517d7b708a) の序章・第1〜9章・付録から重複を除いた958見出し、関連用語700件、規格番号やプロトコル・指針など262表記。未登録の規格番号や版は推測しません。
- 一般語には手作業の読み・活用に加え、[Mozc 公開辞書](https://github.com/google/mozc/tree/83e3c2bc7dd937cdfaeefc12dffce68a1e4a58bb/src/data/dictionary_oss) から選んだ32,699の読みを収録しました。[出典と更新方法](docs/vocabulary.md) と [辞書の利用条件](data/mozc/LICENSE) を参照してください。

## 開発環境で入力画面と CLI を使う

![打継の入力画面。1行目は確定済み。2行目の誤字を補正し、Amazon DynamoDBを候補から固定した状態](docs/screen.png)

プロジェクト直下で実行します。Rust 1.85 以上と対象 OS のリンカーが必要です。入力画面には JDK 17 以上と日本語フォントも必要です。

```sh
cargo build --release --locked --offline
java tools/Uchitsugi.java
```

上記の Artifacts の **Uchitsugi-Source-offline** を展開し、さらに `uchitsugi-ime-0.2.0-offline.zip` を展開すると、Cargo の依存ソースと設定が入ったプロジェクトが得られます。Rust、リンカー、JDK は各端末に用意してください。通常のソースツリーで Cargo のキャッシュが空の場合は、接続できる開発端末で一度 `cargo fetch --locked` を実行します。実行時にダウンロードする機能はありません。

Windows で Java の既定の文字コードが UTF-8 以外の場合は、上の2行目を次の2行に置き換えます。

```powershell
javac -encoding UTF-8 -d target/gui tools/Uchitsugi.java
java -cp target/gui Uchitsugi
```

WebAssembly 版を手元で作るには、ビルドの準備時に `rustup target add wasm32-unknown-unknown` を実行します。Python 3.11 以上で `python3 tools/browser.py` を実行すると `dist/web/Uchitsugi.html` ができます。生成後は単体で動作します。再配布する場合は `NOTICES` も一緒に保管してください。

### 単独の試験画面で1文を入力する

1. 画面の「AWS と日本語」を押すか、入力欄で `lambdades3nifairuwohozonsuru` と打ちます。空白や Space キーでの変換開始は不要です。
2. 「AWS LambdaでAmazon S3にファイルを保存する」と表示されます。変換中に Backspace で1打戻し、打ち直してみてください。
3. 文節「AWS Lambda」を選び、候補「lambda」を押すと、この語だけを原文で固定できます。「固定を解除」で自動変換に戻ります。
4. F10 で未確定部分の全打鍵を表示し、再度 F10 で戻します。Enter は確定、確定後の Enter は改行、Esc は取消です。

橙色は補正・提案を表します。誤字補正と短縮名は表示中でも切り替えられます。貼り付けは元の文章を維持します。画面は試験用で、終了後に本文を保存しません。

| 打鍵 | 文章モードの確定結果 |
|---|---|
| `kyouhaiitenkidesu.` | 今日はいい天気です。 |
| `lamdbadedyanmodbwokoushinsuru.` | AWS LambdaでAmazon DynamoDBを更新する。 |
| `ekstoecsnochigai` | Amazon EKSとAmazon ECSの違い |
| `pythondefastapiwotsukuru.` | PythonでFastAPIを作る。 |
| `AWS CloudFront` | AWS CloudFront（Amazon CloudFront は選択候補） |
| `DynamoD` | Amazon DynamoDB（打鍵中は DynamoD を維持） |
| `lambda x: x + 1`、`s3:GetObject`、`MyLambdaHandler` | 入力どおり |

### 端末で再生する

```sh
target/release/uchitsugi --trace lambdades3ni
target/release/uchitsugi --short lambdades3nifairuwohozonsuru
target/release/uchitsugi --no-fix Lamdba
target/release/uchitsugi --context shell "aws s3 ls"
```

Windows の実行ファイルは `.\target\release\uchitsugi.exe` です。引数を省くと標準入力を行単位で読み、各行を1打ずつ処理して確定結果を出します。`--raw` は原文指定、`--` はオプションの終端です。実際の機密情報をコマンドライン、標準出力の記録、端末の履歴へ残さないよう、再生には合成例を使ってください。

Linux と macOS では `python3 tools/live.py` で端末内の1行デモも起動できます。↑↓ で文節移動、Tab で候補選択、Shift+Tab で固定解除、F2 で短縮名、F3 で誤字補正、F10 または Ctrl+R で原文表示、Ctrl+C で終了します。

## 再現と検証

```sh
node tests/baseline.mjs
cargo test --locked --offline --workspace --all-targets
cargo test --locked --offline -p uchitsugi --test cases -- --nocapture --test-threads=1
cargo run --locked --offline --release --example evaluate -- --check --verbose
```

Linux x86_64 での一括確認は `python3 tools/verify.py --bench` です。Python 3.11 以上、Node.js、Rust の rustfmt と Clippy、JDK、C11 と C++17 のコンパイラーを使います。Windows GNU の Rust ターゲットと llvm-nm がある場合は `--windows-gnu` を追加できます。ベンチマークには実行環境と負荷が影響します。

同梱68件、登録76語、追加72例を検査し、辞書ごとの第1候補、上位候補、誤補正と遅延を別集計しています。[0.2.0 の試験結果・残る課題](docs/verification.md) には失敗例と実機確認が必要な範囲も載せています。[第1段階の記録](docs/report.md) に同梱の試作で一致しなかった7件があります。

## 開発資料

- [開発依頼書](UCHITSUGI.md) と [共通エンジンの設計・イベント仕様](docs/architecture.md)
- [4社のクラウド・情報工学・規格の出典と更新方法](docs/vocabulary.md) と [試験データの扱い](tests/README.md)
- [Windows・macOS の統合状況と実機での試験手順](docs/native.md)
- [元のブラウザ試作](reference/TechIME-Live.html) と [同梱の期待値](tests/cases.json)

`python3 tools/package.py` はローカルの Cargo キャッシュから依存ソース付き ZIP を再作成します。収録ファイルを明示し、社内辞書、ユーザーの入力、実行ファイル、ビルド生成物を除外します。

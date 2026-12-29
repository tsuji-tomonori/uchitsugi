# 打継（うちつぎ） | Uchitsugi IME

半角英数のまま打ち続けると、日本語、英語、技術用語を1打ごとに変換します。Rust の共通エンジン、キー再生 CLI、入力画面が動作します。変換は端末内で完結します。

**第1段階の開発版です。** Windows と macOS の入力ソースへの統合は試作中です。OS に登録して他のアプリへ入力する機能やインストーラーは、まだ利用できません。

![打継の入力画面。1行目は確定済み。2行目の誤字を補正し、Amazon DynamoDBを候補から固定した状態](docs/screen.png)

## 試す

プロジェクト直下で実行します。Rust 1.85 以上と対象 OS のリンカーが必要です。入力画面には JDK 17 以上と日本語フォントも必要です。

```sh
cargo build --release --locked --offline
java tools/Uchitsugi.java
```

オフライン版 ZIP には Cargo の依存ソースと設定を同梱しています。Rust、リンカー、JDK は各端末に用意してください。通常のソースツリーで Cargo のキャッシュが空の場合は、接続できる開発端末で一度 `cargo fetch --locked` を実行します。実行時にダウンロードする機能はありません。

Windows で Java の既定の文字コードが UTF-8 以外の場合は、上の2行目を次の2行に置き換えます。

```powershell
javac -encoding UTF-8 -d target/gui tools/Uchitsugi.java
java -cp target/gui Uchitsugi
```

### 1文を入力する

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
cargo run --locked --offline --release --example evaluate -- --verbose
```

Linux x86_64 での一括確認は `python3 tools/verify.py --bench` です。Python 3.9 以上、Node.js、Rust の rustfmt と Clippy、JDK、C11 と C++17 のコンパイラーを使います。Windows GNU の Rust ターゲットと llvm-nm がある場合は `--windows-gnu` を追加できます。ベンチマークには実行環境と負荷が影響します。

初期の合否判定は同梱68件、登録76語、操作 K01〜K04 のすべてを通過しました。試作の不一致7件、追加例の初回と調整後、残る誤変換、通信制限下の試験、画面の遅延、実機未検証の範囲は [検証記録](docs/report.md) にあります。

## 開発を続ける

- [開発依頼書](UCHITSUGI.md) と [共通エンジンの設計・イベント仕様](docs/architecture.md)
- [辞書の表記と確認先](data/aws-sources.tsv) と [試験データの扱い](tests/README.md)
- [Windows・macOS の統合状況と実機での試験手順](docs/native.md)
- [元のブラウザ試作](reference/TechIME-Live.html) と [同梱の期待値](tests/cases.json)

`python3 tools/package.py` はローカルの Cargo キャッシュから依存ソース付き ZIP を再作成します。収録ファイルを明示し、社内辞書、ユーザーの入力、実行ファイル、ビルド生成物を除外します。

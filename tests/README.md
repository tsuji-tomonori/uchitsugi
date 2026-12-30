# 試験データの扱い

- `cases.json` と `baseline.mjs` は同梱版を維持する。`starter.sha256` で試作・期待値・辞書・仕様も照合する。
- `cases.rs` が新エンジンに印字可能な ASCII を1打ずつ送り、途中での原文・カーソル・確定の有無と最後の確定文字列を検査する。独立したケースの失敗は ID とともに出す。
- `additional.tsv` は追加の合成例。3列は ID、打鍵列、期待値。期待値の `=` は原文の維持を表す。全件を文章モードで試す。初回測定後に開発へ使ったため、汎用精度の推定には用いない。
- `validation.tsv` は追加の60件。初回測定とその後の改善を分け、`examples/evaluate.rs` で不一致 ID とともに報告する。実行時の辞書に取り込まない。
- `workday.tsv` は生活・業務・混在文の60件、`engineering.tsv` は各社10件ずつと情報工学・規格・英文・コマンド各10件の80件。`workday.rs` が1打ずつ確定まで再生する。英文・コマンドの `=` では空白や大文字小文字も比較する。追加後に調整へ使用したデータは回帰試験として扱う。
- `operations.tsv` は AWS の読みを先頭に置いた文20件、コード、URL・URI、識別子、コマンド各10件。全件を文章モードで評価する。変更前の `f013488` では読み2件とコード3件が不一致だった。修正後はこの60件も回帰試験とする。`guards.rs` で宣言や JSON の入力途中も確認する。
- `numbers.tsv` は章・節、日時、助数詞、技術文各10件と数字を含む技術表記・保護対象20件。`workday.rs` で候補固定と取消、時間の「後」「ごとに」の区切りも確認する。`src/compiler.rs` で数字専用の読みを展開し、先頭のゼロを含めた全候補を照合する。
- `mixed.tsv` は英字の技術名詞を含むクラウド・開発文各20件、英文10件、識別子・コマンド20件。単独では英字のままにしたい語が日本語の文で使えるかを調べる。`examples/evaluate.rs` の `compound_report` は英字の別読みの連結と、動詞や技術語を前に付けた組み合わせを作り、登録済みの技術名に一致する場合と原文を維持する場合を別に数える。
- `development.tsv` はデータベース・CI・運用の混在文、英文、SQL、識別子・コマンドの各10件。`examples/evaluate.rs` の `boundary_report` では正しい英字の用語や別名を助詞・短文と組み合わせる。記号に続く英単語の原文維持は別集計とし、どちらも最初の候補の不一致を検出する。
- `services.tsv` は AWS の20例、Google Cloud・OCI・Azure の各10例、英単語と英文10例、コマンド・識別子10例。変更前の `df88264` で測定後、回帰試験に追加した。`boundary_report` はドットを含む名称など44種類に3文字以上の英単語を続け、`compound_report` は英単語に `Service` や `Name` などを続けた識別子も検査する。
- `japanese.tsv` は ID、打鍵、共通の読み、期待表記の4列。打継と Mozc の比較用40例。`examples/mozc_probe.rs` が読みと句読点をそろえる。打継は実際のローマ字から、Mozc は対応するかなから変換する。既存 IME 全体との打鍵比較は別途必要。
- `glossary.rs` は4社・規格・情報工学・識別子の確定と候補を確認する。`src/catalog.rs` は表示名、別名と読みを単体・文中で照合。`src/compiler.rs` は cs-doc の全見出しと関連語について、読みのローマ字表記を展開して候補の有無と第1候補を別に検査する。読みの表記揺れは統計的に独立した文例に数えない。AWS の名称は `AWS` と `Amazon` を入れ替えたときに、原文を保ったまま候補から正式名を選べることも調べる。入れ替えた結果も登録表記になる場合は正しい入力として扱う。
- `examples/evaluate.rs` の `literal_report` は、原辞書、追加 AWS、技術語、クラウドと規格の表示名から ASCII 英数字を取り出す。`Amazon `・`AWS ` を省いた形も含めて重複を除き、18種類の URL、識別子、ファイル名、コード、SQL、コマンドなどを生成する。文章モードで1打ずつ入力し、Enter 後に原文と完全一致するかを種類別に数える。`--check` で改変と母数の減少を検出する。
- `punctuated_pairs` は `aws-sources.tsv` と `cloud.tsv` の表示名に対して、`Pub/Sub` や `Node.js` など記号を含む10語を前後に置いた文を生成する。句点を除いた同じキー列に `.json` を付けたものと `src/…/config` に埋めたものは原文維持を期待する。製品どうしの互換性や移行の可否は評価しない。
- 同じ評価用プログラムの `mutation_report` で各1打の誤りを単体と文中で測る。文中では同じ誤打に「を使う」と「の設定」の2通りを続け、文末までを比較する。別の登録名や英単語に一致する場合は除外を記録し、正しい入力として別に測る。誤打の種類ごとの第1候補と上位3候補を両方出力する。`--check` はこの合成例の上位3候補から正解が消えた場合に失敗する。
- `composition.rs` と `editing.rs` は操作と状態遷移を検査する。`guards.rs` は誤補正、保護範囲、ローマ字の回帰試験。`cli.rs` は実プロセスのテスト。
- `ScreenTest.java` と `terminal.py` はデモ画面、`native.cpp` は Linux での C ABI の確認用。描画、遅延、アプリ間の互換性は環境ごとに分けて記録する。
- `native/windows/test-install.ps1` は使い捨ての Windows で導入・有効化・TSF からの RichEdit 編集・更新・無効化・削除を検査する。`windows/Editor.cs` は WPF と TSF の連携を試す。別のアプリやデスクトップ全体にはキーを送らない。設定ツールの状態読み取りは有効、無効、登録を確認できない状態を順に照合する。
- `native/macos/AppTest.inc` は AppKit での未確定処理・候補の配置・除外を調べる。`native/macos/SetupTest.inc` はファイルの衝突・上書き防止に加え、GitHub の使い捨て環境のみで TIS 登録と有効化の成否を確認する。手動での追加を要する場合は選択試験を未実施とする。`native/macos/test-image.sh` はビルド元の Mac と別の CPU の Mac の両方で同じ DMG を検証する。
- `native/macos/WebTest.inc` は GitHub の Mac 内に限り、WKWebView と実際の HTML 入力欄で未確定・候補固定・解除・確定・取消を試す。テスト対象のビューへの合成入力で、OS の IMK による別アプリへの配送は含まない。
- `node tests/browser.mjs` は生成した `dist/web/Uchitsugi.html` の埋め込みモジュール、元の68例、体験用20例を確認。`node tests/chrome.mjs` は Linux の Google Chrome を一時プロファイルと通信パイプで起動し、オフラインで操作・選択・取消・画面幅・外部リクエストを確認する。合成した変換イベントでは実際の OS の IME は起動しない。

追試はプロジェクト直下で `cargo test --locked --offline --workspace --all-targets`。画面試験を含めた手順は [README](../README.md) を参照。

# 共通エンジンの設計

## 責務と境界

1. ホストが入力欄・アプリ・ショートカットを先に判定する。保護欄ではキーを渡さず、セッションを破棄する。通常欄でも確定済み本文、選択範囲の元の文字、貼り付けの内容はホスト側に置く。
2. Rust のセッションが印字可能な ASCII の未確定列、選択範囲、固定した語、設定、更新番号を持つ。変換は未確定列だけを読む。表示文字列から元のキー列を逆算しない。
3. 原文指定、固定範囲、コード等の保護範囲を先に分ける。残りをキー位置を頂点とする経路探索で分割する。正式表記、読み・別名、一般語、かな、誤字、原文を照合する。短い略称と正しい語を誤字で置き換えない。未完成の綴りの扱いは確定時に再判定する。
4. 日本語の読みを処理する部分は独立させる。Mozc との接続は日本語区間だけを対象にし、辞書単体で処理できるようにする。既存 IME 全体の改変は避ける。打継が混在文の原文・固定・保護の優先順位を所有し、各 OS で同じ操作試験を再生するため。
5. ホストには未確定表示、原文と表示の範囲、候補、更新番号と、そのイベントで発生した確定または取消を返す。ホストは自身の未確定範囲だけを更新する。候補の採用には同一セッションの同一更新番号が必要。

## 座標と寿命

原文は ASCII の打鍵位置、画面は UTF-16 コード単位で、いずれも 0 始まりの半開区間。原文と表示は文節単位の対応を持つ。文節内の位置は近似し、サロゲートペアや結合文字の途中を表示カーソルにしない。確定、取消、フォーカス変更で原文と候補を手放す。最初の Enter は未確定があれば確定だけを行う。次の Enter はホストに委ねる。

## ビルドと実行の分離

[build.rs](../build.rs) が [辞書コンパイラー](../src/compiler.rs) で用語・別名・読み・活用・1打誤りを展開し、衝突を検査して `letters.bin`、`states.bin`、`terms.rs` を生成する。[検索側](../src/dictionary.rs) は幅優先に並べた接頭辞トライの枝範囲と値の添字をたどる。小さい枝集合は順に走査し、大きい集合は二分探索する。辞書はコンパイル時に実行ファイルへ埋め込み、OS ごとに別の辞書更新サービスを常駐させる必要がない。

[一般語の補助辞書](../src/lexicon.rs) は Mozc の公開辞書から抽出済みの32,699読み・37,232候補を使う。かな先頭2文字から対象行を絞る索引と UTF-8 の行オフセットもビルド時に生成する。打鍵時にはローマ字をかなに分解し、同じ読みで始まる範囲を狭めながら照合する。入力の途中でファイルやネットワークへ問い合わせない。読みの境界、コスト、候補順位は打継の規則で決まる。

Windows は TSF の編集セッション、macOS は InputMethodKit の未確定範囲を持つ。どちらも [同じ C ABI](native.md#共通の受け渡し) で変換結果を準備し、ホストの編集が成功したときだけセッションの変更を採用する。候補の表示位置とフォーカスはホスト側で管理する。ローカル HTML 体験版は [WebAssembly の窓口](../examples/browser.rs) 経由で共通エンジンを使う。外部関数のインポートはゼロ。各入力画面と CLI は入力を利用者の操作に応じて表示するが、変換エンジンに履歴、学習、本文ログは設けない。

### 数字と日本語のつなぎ目

[日本語の辞書](../data/japanese.tsv) で読みの先頭に `*` を付けた行は、数字の直後でだけ照合します。例えば「かい」を常に「回」にすると、普通の日本語にも影響します。辞書をコンパイルする際、助数詞などの読みを、印字可能な ASCII からは到達できない枝に分けています。連続する数字の先頭でだけその枝を引き、数字と後続の読みを一つの文節として評価します。数字は数値に変換しないので、`007kai` の先頭のゼロは候補を巡回しても残ります。

同じ範囲に登録された技術名があればその語を優先します。数字に続く読みは小文字のときだけ照合します。`dai` の「第」は直後に数字と助数詞などが続く場合に限り、`dai3shou` は「第3章」になります。コードや URL などの保護、入力者が選んだ候補や原文の固定は数字の変換にも適用します。

## 変換の経路

```text
  TSF / InputMethodKit / ブラウザ体験版 / Swing / 端末
        │  許可した欄の打鍵・編集イベント
        ▼
  Session  ──  原文、文中位置、固定範囲、設定、更新番号
        │
        ├─  原文指定・コード欄・シェル欄を素通し
        ├─  固定範囲と保護区間を分離
        ▼
  辞書トライと末尾からの動的計画法
  正式名・別名・読み・一般語・活用・かな・誤打・原文
        │
        ├─  任意の日本語変換器へは未固定の日本語の読みだけ
        ▼
  文節、複数候補、UTF-16 の表示範囲、今回の確定・取消
```

[セッション](../src/session.rs) は1打ごとに未確定区間を再評価する。直前の表示を次の入力に使うと `lamdba` から元の誤打を復元できない。そこで打鍵を唯一の編集元とし、原文が変わるたびに表示と対応表を作り直す。確定済み本文はホストの所有物で、共通エンジンはそのコピーも周辺の本文も要求しない。

[保護判定](../src/protect.rs) は文脈指定を優先し、文章モードでコマンド・英文らしい列や、URL、パス、引用コード、メール、ARN、リージョン、IAM アクション、名前空間などを検出する。ドットを含む登録語や、バージョンに続く日本語の助詞は境界を再確認する。正規表現に渡すのは ASCII 小文字のコピーで、返す保護区間には元の大小文字と記号を使う。アプリや入力欄の用途をこの推測だけで決めない。

2つの技術名を助詞でつなぐと、`gcpdepub/sub` のように全体がパスに見える。両方の用語、助詞、後続の日本語を確認できる場合に限り、その区間を通常の変換に戻す。パスの区切りや拡張子が残れば保護する。ピリオドの後が `json` など単独の技術名ならファイル名を優先し、次の文を始める手がかりに日本語の語や助詞を使う。

関数宣言や JSON の書き出しが分かるときは、閉じ括弧を待たずにキー列を保護する。SQL や `aws dynamodb query` などのコマンドも先頭の構文で検出し、引数内の製品名を保護する。数値と単位を含む文は、単位以外の部分が既知の助詞・語でつながるときに限り分ける。例えば `1GiBto1GBnochigai` の数値と単位は原文を使い、間の `to` は「と」に変換する。ファイル名やパスに含まれる単位らしい部分は切り出さない。

[経路探索](../src/convert.rs) は打鍵位置ごとに可能な辞書の接頭辞を列挙し、後続区間と合わせた得点で分割を決める。現行の得点は打鍵数を中心とする手調整値。長い正式名に有利なように文節数に小さい減点を置き、同じ長さなら正しい表記を誤字候補より優先する。未登録の英字が語の途中に残ったときは、`ociobjectstorageclient` 内の `cli` のような部分一致を採用せず、単語全体を原文で残す。末尾で入力中の子音は保留し、`lambdad` から `lambdade` まで連続入力できる。機械学習の確率や文法解析の結果としては扱わない。

- [ローマ字表](../data/romaji.txt) から、拗音、促音、撥音、長音、訓令式とヘボン式の一部の揺れを展開する。1読みにつき最大64表記。`n` は後続の母音や確定操作によって再解釈する。
- 英字の別読みを持つ語は [英単語](../data/english.txt) とも照合する。単独や英字の連結では原文を保ち、日本語に続く文節や助詞を手がかりに変換する。例えば `iamRole`、`iamrole` はそのまま、`iamrolewo` は「IAMロールを」になる。`readMessage` は英語の動詞の直後の大文字が識別子の手がかりになる。一方、`OpenAPIwotsukau` の先頭は「OpenAPI」の直後に助詞があるため、「OpenAPIを使う」に変換できる。
- 技術語や読みと衝突しない4文字以上の英単語は、助詞が続いても綴りを保てるように辞書へ入れる。`extract` のように誤打候補とも競合するときは原文を先頭に残す。英単語の連結を識別子と判定する前に、全体が1語で読めないかを確認する。`youryou` は `your` と `you` に分けず「容量」を優先する。ドットを含む登録語も末尾まで確認し、`node.jsnode` はそのまま、`node.jsdeAPIwotsukuru.` は「Node.jsでAPIを作る。」とする。
- 英字の途中で一般名詞として分割する場合に小さく減点し、`eventacr` を `event` と `acr` に分けるよりも `Eventarc` の転置を優先する。末尾までが英語の名詞ならこの減点は行わない。`azurefunction` は単独では原文のまま、続けて `wotsukau` と打つと「Azure Functionsを使う」になる。
- [一般語](../data/japanese.tsv) は読みごとに候補を持つ。[動詞](../data/verbs.tsv) は五段・一段・「行く」の活用を [規則](../src/verbs.rs) で展開する。同音の表記は既存の候補を優先し、可能形を後に置く。例として「かえる」は「帰る」「変える」「買える」が残る。一部の同音語は未確定の直前2文節までと後続の打鍵を手がかりに候補順を変える。例として「雪が降る」「手を振る」を区別する。確定済みの周辺文脈は利用しない。
- 「作ろう」などの意向形は主に文末、句読点の前、「か」「と」などの前で使う。語の途中で「飛行機」の一部を「引こう」と解釈するのを抑える。単独の「移行」「多層」「並行」と、文中の「学校に行こう」「1を足そう」「学校へ行こう」は候補の順序で区別する。
- [誤打](../src/typo.rs) は原則6文字以上の製品名から1編集だけを列挙する。隣り合う2文字の交換、脱字、重複、QWERTY の隣接打鍵を扱う。短い略称に近似一致を使わない。余分な1文字や遠いキーの置換は候補に留める。5文字の頭文字だけが大文字の製品名も、余分な1打の場合は候補にできる。
- 競合する読みがあれば後続の助詞を調べる。`sagemakerni` の「に」を SageMaker AI の一部として補正せず、`ocirto` は `OCIR` と「と」に分ける。長い名前を2語に分けた結果が PostgreSQL と SQL のように重複する場合は、1語の誤打から復元できるかを調べる。確信の低い綴りは原文を第1候補とし、後続の助詞を残したまま F6 で選び直せる。
- `DynamoD` は正しい表記の途中でもあるため、入力中は補正を待ち、確定時に再評価する。`AWS CloudFront` のように利用者が異なるブランドを明示した場合は自動変更しない。候補を選んだ区間は固定し、区間内を編集すると解除する。前方への挿入や削除では固定位置をずらす。
- 未確定が長いと、文全体に対する仕事量は打鍵数に対しておおむね二次的に増える。現状は編集の正しさを優先し、長い文の再分割範囲の限定や差分通知を今後の改善対象にする。

## イベントと返り値

Rust からは `Session::new`、`Session::key`、`Session::apply`、`Session::state` を使う。常駐する入力画面は最初の1打を受ける前に `warm_up()` で正規表現やかな表などを初期化できる。CLI の `--json` は1行1イベントで同じ型を使う。次の入力を順に与えると、最後の Enter にだけ「AWS Lambda」の確定が返る。

```jsonl
{"op":"focus","context":"prose"}
{"op":"key","key":"l"}
{"op":"key","key":"a"}
{"op":"key","key":"m"}
{"op":"key","key":"b"}
{"op":"key","key":"d"}
{"op":"key","key":"a"}
{"op":"key","key":"Enter"}
```

| op | 引数または動作 |
|---|---|
| `focus` | `context` は `prose`、`code`、`shell`、`protected`、`excluded`。古い候補を破棄する。保護・除外は処理停止。 |
| `key` | `key` は印字可能な ASCII 1文字、Backspace、Delete、Left、Right、Home、End、F10、Enter、Escape のいずれか。 |
| `select` / `select_display` | `anchor` と `cursor` は順に選択始点と現在位置。前者は原文、後者は表示の座標。 |
| `choose` | `revision`、`segment`、`choice` で文節の候補を選択し、固定する。添字は0始まり。 |
| `unlock` | `revision`、`segment` で固定を解除する。古い番号や不正な添字は無効。 |
| `options` | `raw`、`short`、`fix` の**一式を置換**する。省略値は順に false、false、true。 |
| `commit` / `cancel` | 確定または取消。ホスト側で置換前に選択されていた本文は取消時に復元する。 |
| `blur` / `paste` | 必要な確定を先に返す。貼り付け内容は渡さずホストに任せる。blur 後は次の focus まで停止。 |

応答の `handled` が偽ならホストの通常操作を妨げない。先に `commit` があれば同じホストの未確定範囲へ反映し、`cancelled` なら取り消す。`raw` が未確定の元キー列、`preedit` が表示、`selection` が表示上の選択、`segments` が文節ごとの原文・表示範囲、`kind`、`choices`、`locked` を持つ。原文モードでも元キー列は保持する。`protected` と `excluded` はキーを処理しない。ホスト側で保護欄のキーを渡さないことが前提となる。

## 辞書の更新と分離

- [元の76語](../reference/terms.json) は固定する。追加する AWS 語は [aws.json](../data/aws.json)、追加の読みは [readings.tsv](../data/readings.tsv)、他の技術語は [technical.tsv](../data/technical.tsv) に置く。入力の期待値は辞書に取り込まない。
- [確認先の一覧](../data/aws-sources.tsv) は版、表示名、公式 URL、入力された場合に保持する長い正式名を管理する。更新時に表示名集合・重複・出典・再入力を照合する。公式サイトの変更検出は人が行い、変換中のウェブ照会は行わない。短縮形は先頭の `AWS ` または `Amazon ` を外したもの、あるいは [GKE、AKS、OKE などの短縮名](../src/catalog.rs) を使う。
- 4社の表示名、規格、略称、旧称、cs-doc の見出しと読みは [辞書の範囲と手入れ](vocabulary.md) を参照。旧称や事業者名を明記した表記は `renames.tsv` に対応先があれば追加候補を表示する。
- サービス表示名と API の識別子は別に扱う。[Amazon S3 の公式解説](https://docs.aws.amazon.com/AmazonS3/latest/userguide/Welcome.html) の長い名称も維持し、`s3:GetObject` は設定用の文字列として保護する。[CodeDeploy の製品ページ](https://aws.amazon.com/codedeploy/) と [ユーザーガイド](https://docs.aws.amazon.com/codedeploy/latest/userguide/welcome.html) のブランド表記に差があるため、ここでは同梱表記とユーザーガイドに合わせて AWS CodeDeploy を採用した。X-Ray は [開発者ガイド](https://docs.aws.amazon.com/xray/latest/devguide/aws-xray.html) を参照した。
- 社内用語は UTF-8 の別 TSV に分ける。1列目は表示名、2列目以降は打鍵の別名。日本語表示には最低1個の ASCII 別名を付ける。1行の例は `打継開発部`、タブ、`utidev`。先頭が `#` の行はコメント。個別の正確な綴りだけを登録し、誤打辞書には加えない。
- 絶対パスの環境変数 `UCHITSUGI_ORG_TERMS` を明示したビルドだけがこの辞書を埋め込む。辞書の検査はビルドとテスト時に行う。既存の別の用語に同じキーが割り当てられているとビルドが失敗する。追加後は必ずテストする。実行時のファイル読み込みや入力学習はない。

```sh
export UCHITSUGI_ORG_TERMS="$PWD/private/terms.tsv"
export CARGO_TARGET_DIR="$PWD/target/organization"
cargo test --offline --locked --workspace --all-targets
cargo build --offline --locked --release
unset UCHITSUGI_ORG_TERMS CARGO_TARGET_DIR
```

社内版はバイナリ・ビルドキャッシュにも用語が入る。公開用とは別の場所で管理する。サンプル画面が起動するのは通常の `target/release` の実行ファイル。上の分離ビルドは `target/organization/release/uchitsugi` で確認できる。

## 一般日本語と Mozc の境界

[日本語変換器のインターフェース](../src/japanese.rs) は、連続する未固定の日本語読みだけを返す。読みが技術用語、保護区間、固定語をまたぐことはない。変換器を使えないときも内蔵辞書の表示を維持する。変換器の提案を利用者が選んだときは `accept_japanese` が更新番号と現在の読み範囲を照合する。

[1文の接続試験](../examples/mozc_probe.rs) は `kyouhaiitenkidesu.` から `きょうはいいてんきです` を抽出する。[Mozc の converter_main](https://github.com/google/mozc/blob/83e3c2bc7dd937cdfaeefc12dffce68a1e4a58bb/src/converter/converter_main.cc) の標準入力に `startconversion` で渡し、返った各文節の読みが元の読みと一致した場合だけ第1候補を連結する。一時プロファイルを使う合成例専用コマンドで、通常の変換では起動しない。

[Mozc のビルド手順](https://github.com/google/mozc/blob/83e3c2bc7dd937cdfaeefc12dffce68a1e4a58bb/docs/build_mozc_for_linux.md) に従って[固定版ソース](https://github.com/google/mozc/tree/83e3c2bc7dd937cdfaeefc12dffce68a1e4a58bb)、Bazelisk、ビルド依存を接続できる開発端末に用意する。[ビルド定義](https://github.com/google/mozc/blob/83e3c2bc7dd937cdfaeefc12dffce68a1e4a58bb/src/converter/BUILD.bazel) 上で該当ターゲットはテスト用。Mozc の src でのビルド例と打継側での試験例は次のとおり。

```sh
# Mozc の src ディレクトリで実行
bazelisk build --config release_build --jobs=4 //converter:converter_main
# 打継のプロジェクト直下で実行
cargo run --locked --offline --example mozc_probe -- /path/to/mozc/src/bazel-bin/converter/converter_main
# 打継のみで40例を測定
cargo run --locked --offline --example mozc_probe -- --compare
# 同じ40例の共通の読みに対して Mozc の第1候補と比較
cargo run --locked --offline --example mozc_probe -- --compare /path/to/mozc/src/bazel-bin/converter/converter_main
```

OSS の実行用データ `data_manager/oss/mozc.data` と品詞の `data/dictionary_oss/id.def` を含む runfiles を維持する。[別の検証ジョブ](../.github/workflows/dictionaries.yml) のように Mozc の src を作業ディレクトリとして実行し、実行ファイルの次に `bazel-bin/data_manager/oss/mozc.data` の絶対パスを指定することもできる。変換エンジン本体は Mozc を起動しない。将来サービスへ組み込む場合は [ConverterInterface の StartConversion](https://github.com/google/mozc/blob/83e3c2bc7dd937cdfaeefc12dffce68a1e4a58bb/src/converter/converter_interface.h) を呼ぶ薄い接続層を検討する。デバッグ用標準出力の形式への依存、変換ごとのプロセス起動、履歴・学習の副作用を避けるため、サービスに組み込む前に実装と設定を検証する。

# 打継のインストールと使い方

## 最初に確認すること

[Desktop](https://github.com/tsuji-tomonori/uchitsugi/actions/workflows/desktop.yml) で目的の版のコミットとジョブの成功を確認し、画面下の Artifacts から ZIP を取得します。[GitHub へのログインと読み取り権限](https://docs.github.com/en/actions/managing-workflow-runs/downloading-workflow-artifacts) が必要です。期限切れの場合は [ローカルビルド](#ソースから作る) でも同じ形式を作成できます。試す前に文書を保存し、使い慣れた入力ソースを残してください。業務用に承認した版ではありません。

ZIP を展開したフォルダーで、Windows は PowerShell、Mac はターミナルから確認できます。照合できるのはファイルの整合性です。入手先とコミットも併せて確認してください。

```powershell
$installer = "Uchitsugi-Setup-x64.exe"
$expected = ((Get-Content "$installer.sha256" -Raw) -split '\s+')[0]
if ((Get-FileHash $installer -Algorithm SHA256).Hash -ne $expected) { throw "SHA-256 mismatch" }
```

```sh
shasum -a 256 -c Uchitsugi-macOS-universal.dmg.sha256
```

ブラウザ体験版は Windows なら上の `$installer` を `"Uchitsugi.html"` に替えて、Mac なら `shasum -a 256 -c Uchitsugi.html.sha256` で確認します。ソース版も内側の ZIP と同名の `.sha256` を使います。Windows 用 EXE、Mac 用 DMG、ブラウザ体験版のどれも利用時に Rust や Python を別途インストールする必要はありません。

Windows は Authenticode 署名前、macOS はローカル検証用のアドホック署名で、Developer ID による署名と公証は未実施です。OS や組織のポリシーが起動を拒否する場合があります。照合エラーや出所不明の警告がある場合は実行を中止してください。SmartScreen や Gatekeeper の保護設定は維持してください。

## Windows 11 x64

1. [言語とキーボードの設定](https://support.microsoft.com/ja-jp/windows/hardware/input-devices/manage-the-language-and-keyboard-input-layout-settings-in-windows) で日本語と、戻り先の Microsoft IME などを確認します。日本語の追加が必要な場合は OS 側であらかじめ済ませます。
2. `Uchitsugi-Setup-x64.exe` を実行します。管理者権限で Program Files に配置し、日本語の TSF キーボードとして登録します。打継を使うユーザーで、必要ならスタート → Uchitsugi → 「打継を有効にする」を選びます。
3. **Windows + Space** で「打継 (Uchitsugi)」を選び、対応する64ビットの文章欄で `lambda` と打ちます。入力中の表示が「AWS Lambda」になれば、Enter で確定します。
4. 表示されない場合は日本語の「言語のオプション」→「キーボードの追加」を確認します。アプリの再起動、サインアウトと再サインインで再確認します。CLI だけ確認する場合は PowerShell で `& "$env:ProgramFiles\Uchitsugi\uchitsugi.exe" --trace lambdades3ni` が使えます。

| やりたいこと | 操作 |
|---|---|
| 登録を確認する | スタート → Uchitsugi → 打継の登録状態。現在のユーザーで有効・無効のどちらか、または登録を確認できないことを表示する |
| 今だけ止める | 入力を確定または取消し、Windows + Space で元の入力方式に戻す |
| 一覧から外す | 別の入力方式に戻し、スタート → Uchitsugi → 打継を無効にする |
| 再開する | スタート → Uchitsugi → 打継を有効にする → Windows + Space |
| 更新する | 元の入力方式に切り替え、入力に使っていたアプリを閉じ、新しいセットアップを実行する。DLL は内容に応じた別のフォルダーに配置する |
| 削除する | 保存後に別の入力方式に切り替え、すべての編集アプリを閉じて、設定 → アプリ → インストールされているアプリ → 打継 → アンインストール。DLL の使用中は再起動後の削除になる場合がある |
| 更新を戻す | 同様に切り替え、新版を削除して、手元に保存した旧版のセットアップを実行する。手作業で COM 登録やシステム DLL を消さない |

対象は x64 のプロセスです。32ビットアプリと ARM64 ネイティブの Windows は今回のパッケージの対象外です。端末の全員に影響する登録・削除と、ユーザーごとのキーボードの有効化・無効化は分けています。

## macOS 13 以降

1. `Uchitsugi-macOS-universal.dmg` を開きます。「打継セットアップ」から「インストール・更新」を選びます。現在のユーザーの `~/Library/Input Methods/Uchitsugi.app` に配置し、入力ソースを登録します。
2. [システム設定 → キーボード → テキスト入力 → 編集](https://support.apple.com/ja-jp/guide/mac-help/mchl84525d76/mac) を開きます。「打継」がなければ「＋」を押し、日本語から「打継」を追加します。候補にない場合はログアウトしてログインし直し、同じ画面を確認します。メニューバーの入力メニューで「打継」を選びます。
3. テキストエディット等の通常欄で `lambda` を入力し、変換と Enter 確定を試します。DMG は取り出して構いません。無効化・削除用に DMG を保管します。

| やりたいこと | 操作 |
|---|---|
| 登録を確認する | DMG 内の「打継セットアップ」を開く。冒頭に配置、登録、有効化、選択の状態を表示する。確認だけなら「キャンセル」を押す |
| 今だけ止める | 入力を確定または取消し、入力メニューから他の入力ソースに戻す。設定によっては [Control + Space](https://support.apple.com/ja-jp/102650) も使える |
| 一覧から外す | 別の入力ソースに戻し、同じ DMG のセットアップで「無効にする」。残る場合は入力ソースの編集で打継を選び「−」で外す |
| 再開する | 入力ソースに再追加するか、セットアップの「インストール・更新」を選ぶ |
| 更新・復旧する | 保存後に別の入力ソースに戻し、目的の版のセットアップで「インストール・更新」。新しいアプリを準備後に置き換える。同名の別アプリやリンクは上書きしない |
| 削除する | 他の入力ソースに戻し、セットアップで「アンインストール」→「削除する」。終了できない場合は無効化と再ログイン後にやり直す |

## 導入後に 1 分で確認する

1. Windows は「スタート → Uchitsugi → 打継の動作確認」、Mac は DMG 内の「打継の動作確認.html」を開きます。体験版 `Uchitsugi.html` を開いた場合は「導入したIMEを確認」を選びます。この欄にはページ側の変換エンジンが介入しません。
2. 「AWS と助詞」を選び、**実際のIMEで入力** 欄にフォーカスを置きます。打継に切り替えてから `lambdade` を手で打ちます。未確定の「AWS Lambdaで」が見え、Enter を1回押して一致を確認できれば、この欄での変換と確定は成功です。
3. 「クリア」後に「AWS と誤字補正」も試します。`lamdba` の `d` と `b` が逆でも「AWS Lambda」と表示されます。Esc で取消して、確定済みの文が書き換わらないことを確認します。
4. **Windows + Space** または Mac の **入力メニュー** で英数入力に戻します。`lambdade` が英字のままなら切替は完了です。ページを閉じて終了します。

入力イベントの通知方法はブラウザによって変わります。貼り付けや体験版の再生ボタンでは OS 連携を確認できません。未確定の表示、確定回数、確定結果の順に確認してください。練習には架空の例文を使ってください。

## 入力中のキー

| 操作 | 効果 |
|---|---|
| Backspace / Delete | 表示に展開された文字数にかかわらず、元の1打を削除 |
| ← / →、Home / End | 未確定の打鍵列上で移動。文節内では表示と打鍵の位置が一致しない場合がある |
| F6 / F7 | カーソル左の直近の候補を巡回してその文節を固定 / 直近の固定を解除 |
| F8 / F9 / F10 | 誤字補正 / 短縮表示 / 原文表示を切り替える。Mac では必要に応じて fn を併用 |
| Enter / Esc | 未確定があるときだけ確定 / 取消。2度目の Enter はチャットを送信することがある |

例えば `lambda` の後に F6 を2回押すと `AWS Lambda` → `Lambda` → `lambda` の順で変化します。そのまま `de` を続けて `lambdaで` を確認し、F7 で固定を外します。F6 の候補表示は選択中の候補から最大5件です。入力位置を取得できないアプリや、アプリが候補表示を管理する場合は、本文中の未確定表示で選択結果を確認してください。原文に戻す F10 は機密入力の処理停止にはなりません。切替後の設定は同じ入力セッションで継続するため、不要になったら同じキーでもう一度戻します。未確定のない状態でのファンクションキー、貼り付け、アプリのショートカットはアプリ側の操作です。

## 変換されないとき・変換させたくないとき

- 通常の文章欄で、選択を解除した状態から試します。端末、機密欄、既存の選択や他の未確定範囲、判定できない欄では処理を見送ることがあります。標準入力ソースに戻せば打継は打鍵を受けません。
- Windows Terminal、PowerShell、コマンドプロンプト、Mac のターミナル、iTerm2 などは既定で除外します。VS Code のエディター・コメント・チャット・統合ターミナルなど、同じプロセスの欄を常に見分けられる保証はありません。シェルコマンドや秘密情報は別の入力ソースで入力してください。WSL や CLI への日本語の依頼文は、通常欄で確定してから貼り付けることもできます。貼り付けた内容を実行する前に確認してください。
- 除外するアプリを追加する例です。設定後は対象アプリを再起動し、必要ならログインし直します。Windows は実行ファイル名、Mac は bundle ID を指定します。ここでは VS Code を例にします。削除後も自分で追加した設定は残ることがあります。

```powershell
$key = 'HKCU:\Software\Uchitsugi\ExcludedApps'
New-Item -Path $key -Force | Out-Null
New-ItemProperty -Path $key -Name 'Code.exe' -PropertyType DWord -Value 1 -Force
# この指定だけを解除する
# Remove-ItemProperty -Path $key -Name 'Code.exe'
```

```sh
defaults write local.uchitsugi.inputmethod.Uchitsugi ExcludedApps -array-add com.microsoft.VSCode
# 設定を確認する
defaults read local.uchitsugi.inputmethod.Uchitsugi ExcludedApps
# 独自の除外指定をすべて解除する場合だけ実行する
# defaults delete local.uchitsugi.inputmethod.Uchitsugi ExcludedApps
```

## ソースから作る

GitHub からの取得はビルドの準備段階に限ります。Rust 1.85 以上、Python 3.11 以上を使用します。初回は接続できる環境で `cargo fetch --locked` を実行します。依存ソース付き ZIP からのビルドでは省略できます。

**Windows** では MSVC x64、C++17、Windows SDK と Inno Setup 6（日本語言語ファイルを含む）が必要です。x64 Native Tools コマンドプロンプトから実行します。通常のビルドではインストールされません。

```bat
rustup target add x86_64-pc-windows-msvc
call native\windows\build.cmd
```

**macOS** では Xcode のコマンドラインツールと両アーキテクチャの Rust 標準ライブラリを使います。ビルド時のセットアップ試験は一時ディレクトリに限定し、ユーザーの入力ソースを変更しません。

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
sh native/macos/build.sh
```

両方とも `dist/` にセットアップ本体と `.sha256` を作ります。登録試験は使い捨ての GitHub ホスト環境に限定します。[ワークフロー](../.github/workflows/desktop.yml) の手動実行時は [Mac の実行環境](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) を選べます。標準の push では Intel、手動の既定では Apple Silicon で試験します。どちらでも配布物には両方のアーキテクチャが入ります。[配布イメージの試験](../native/macos/test-image.sh) では作成した DMG を両方の CPU の Mac で読み取り専用で開き、セットアップに収録した打継を取り出して登録します。[試験データ](../tests/README.md) と [OS ごとの測定範囲](verification.md) も参照してください。

## 共通の受け渡し

[ヘッダー](../native/include/uchitsugi.h) と [Rust の実装](../native/src/lib.rs) は1入力コンテキストに1ハンドルを割り当てる。複数スレッドで同時使用しない。

1. `uchi_create` で作成する。初期状態は無効。作成に失敗したらキーをホストに返す。
2. 対象アプリと入力欄を先に判定し、許可した文章欄だけで `uchi_focus(s, 1)` を呼ぶ。保護・除外・フォーカス切替時は `uchi_focus(s, 0)` で古い未確定と保留中の処理を破棄する。
3. 許可した単独キーだけを `uchi_prepare` に渡す。0なら通常のキー処理に任せる。1ならフレームの動作に従い、ホストが所有する未確定領域を更新する。UTF-16 のバッファは借用で、OS の再入が起こり得る呼び出しの前にコピーする。
4. `uchi_resolve` に同じチケットと反映の成否を渡す。失敗時はエンジンの直前の状態を保つ。過去のチケット、二重応答、保留中の追加要求を拒否する。文書に書き込んだ後のキャレット移動失敗など、ホスト側の部分的な変更はこの仕組みだけでは戻せない。
5. `uchi_destroy` で解放する。確定済みの文書、クリップボード、アプリ間の本文移送は扱わない。

F6 の `UCHI_NEXT` で `uchi_prepare` に成功した場合、反映前に `uchi_candidate(s, frame.ticket, index, &ptr)` を呼べます。添字0が今回選んだ表記で、以降は次の候補です。戻り値は UTF-16 コード単位数です。範囲外・古いチケット・対象外の操作では長さ0と NULL を返します。借用中のデータは OS 呼び出しの前にコピーします。`uchi_resolve`、`uchi_focus`、`uchi_destroy` 後は参照できません。

Linux では [C++ の連携試験](../tests/native.cpp) で、反映拒否後の再入力、候補固定、解除、表示切替、訂正、二重確定、古いチケット、未完成語の確定、取消を確認した。

```sh
cargo build --locked --offline --release --workspace
c++ -std=c++17 -Wall -Wextra -Werror -Inative/include tests/native.cpp target/release/libuchitsugi_native.a -ldl -lpthread -lm -o target/native-test
target/native-test
```

## OS 側の実装と検証範囲

- [Windows の COM サービス](../native/windows/service.cpp) がキー・フォーカス・終了通知を受け、[編集セッション](../native/windows/tsf.hpp) が [InputScope](https://learn.microsoft.com/en-us/windows/win32/api/inputscope/ne-inputscope-inputscope) とキャレットを確認します。普通の Win32 Edit 系の一部はパスワード指定と実フォーカスを確認した上で扱います。[TSF の未確定範囲](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfcontextcomposition-startcomposition) を更新します。[CI の試験](../native/windows/smoke.cpp) ではインストール済みプロファイルを選択し、専用の ITextStoreACP と RichEdit を接続して TSF に合成キーを渡します。[WPF の試験](../tests/windows/Editor.cs) は TextBox、RichTextBox、パスワード指定の TextBox と PasswordBox を使います。[設定ツール](../native/windows/settings.cpp) の「登録状態」は [TSF の有効状態](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfinputprocessorprofiles-isenabledlanguageprofile) を読み取ります。現在のアプリが選んでいるキーボードは Windows + Space で確認します。[候補一覧](../native/windows/candidates.hpp) は [BeginUIElement](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfuielementmgr-beginuielement) の表示許可と [GetTextExt](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfcontextview-gettextext) の位置に従います。
- [Mac のコントローラー](../native/macos/Uchitsugi.m) は [IMKInputController](https://developer.apple.com/documentation/inputmethodkit/imkinputcontroller) から打鍵を受け、未確定を setMarkedText、確定を insertText で反映します。Secure Event Input、bundle ID、除外設定を先に確認します。[AppKit の試験](../native/macos/AppTest.inc) は NSTextView に対して直接入力します。[WebKit の試験](../native/macos/WebTest.inc) では [WKWebView](https://developer.apple.com/documentation/webkit/wkwebview) でローカルの入力欄を開き、[NSTextInputClient](https://developer.apple.com/documentation/appkit/nstextinputclient) 経由で未確定表示と確定を行います。テスト専用のアダプターが入力欄の選択範囲と変換イベントを読みます。製品版にこのアダプターは含まれません。保護状態の真偽は試験で指定します。システムの保護機能は変更しません。候補はクライアントの `attributesForCharacterIndex:lineHeightRectangle:` から位置が得られた場合に、フォーカスを奪わない NSPanel に表示します。[セットアップ試験](../native/macos/SetupTest.inc) は TIS の登録状態と有効化を別々に確認し、自動で有効にならなかった環境では選択試験が未実施であることを出力します。

## 実機試験の順序

以下は対話ログインした利用者の環境での確認項目です。ホストされた CI の合成入力やブラウザ体験版は別に集計します。Mac の TIS では入力ソース登録後の有効化要求が成功を返しても、有効状態がオフのままの場合がありました。手動の追加と選択を含めて確認してください。

両 OS で、テスト用ユーザーに限定して標準 IME へ戻せることを先に確認する。インストール、入力ソース選択、K01〜K08、無効化、標準 IME 復帰、アンインストール、再起動後の残存確認までを一組として記録する。アプリ名・版、OS・配列、欄の判別結果、未確定の位置、確定回数、画面到達時間、通信・ファイル操作の概要を合成入力で検証する。

| アプリ・欄 | Windows | macOS | 特に確認する挙動 |
|---|---|---|---|
| メモ帳・テキストエディット | 未試験 | 未試験 | 文中の挿入・取消・絵文字・カーソル移動 |
| Edge / Chrome / Safari の通常欄と送信欄 | 未試験 | 未試験 | 最初の Enter が送信にならないこと |
| パスワード欄・プライベート欄 | 未試験 | 未試験 | 打鍵をエンジンに渡さず候補を破棄すること |
| VS Code のコード・コメント・チャット | 未試験 | 未試験 | 欄ごとの区別、明示的な原文・文章切替 |
| Terminal・統合ターミナル・WSL | 未試験 | 未試験 | コマンドを保護し明示した日本語入力を許すこと |

端末のプロンプト記号だけを用途判定に使わない。判別不能なアプリはバージョンごとに記録し、アプリ除外・手動切替と組み合わせる。現時点の判別不能アプリ一覧は実機試験待ち。

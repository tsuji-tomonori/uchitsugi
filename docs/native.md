# Windows・macOS 統合の進捗

共通エンジンと単独の入力画面までは Linux で動作を確認した。以下は第2段階の試作で、両 OS の入力ソースとしての登録、署名、配布、アプリ別の試験は未完了。開発端末の標準 IME 設定を変更する処理は含めていない。

## 共通の受け渡し

[ヘッダー](../native/include/uchitsugi.h) と [Rust の実装](../native/src/lib.rs) は1入力コンテキストに1ハンドルを割り当てる。複数スレッドで同時使用しない。

1. `uchi_create` で作成する。初期状態は無効。作成に失敗したらキーをホストに返す。
2. 対象アプリと入力欄を先に判定し、許可した文章欄だけで `uchi_focus(s, 1)` を呼ぶ。保護・除外・フォーカス切替時は `uchi_focus(s, 0)` で古い未確定と保留中の処理を破棄する。
3. 許可した単独キーだけを `uchi_prepare` に渡す。0なら通常のキー処理に任せる。1ならフレームの動作に従い、ホストが所有する未確定領域を更新する。UTF-16 のバッファは借用で、OS の再入が起こり得る呼び出しの前にコピーする。
4. `uchi_resolve` に同じチケットと反映の成否を渡す。失敗時はエンジンの直前の状態を保つ。過去のチケット、二重応答、保留中の追加要求を拒否する。文書に書き込んだ後のキャレット移動失敗など、ホスト側の部分的な変更はこの仕組みだけでは戻せない。
5. `uchi_destroy` で解放する。確定済みの文書、クリップボード、アプリ間の本文移送は扱わない。

F6 はカーソル左側にある候補の次の表記、F7 は固定解除、F8 は補正切替、F9 は短縮名切替、F10 は原文切替の試験用割り当て。候補ウインドウと OS ごとのキー設定は今後の作業となる。

Linux では [C++ の連携試験](../tests/native.cpp) で、反映拒否後の再入力、候補固定、解除、表示切替、訂正、二重確定、古いチケット、未完成語の確定、取消を確認した。

```sh
cargo build --locked --offline --release --workspace
c++ -std=c++17 -Wall -Wextra -Werror -Inative/include tests/native.cpp target/release/libuchitsugi_native.a -ldl -lpthread -lm -o target/native-test
target/native-test
```

## Windows 11

[TSF 試作](../native/windows/tsf.hpp) は、テキストサービスがコンテキストごとに保持する `TsfComposition` と、[同期の読み書き編集セッション](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfcontext-requesteditsession) を要求する `KeyEditSession` を実装する。キーを消費した場合だけ S_OK を返す想定。実際のキー処理から呼び、キー受理の事前問い合わせには使わない。

[InputScope](https://learn.microsoft.com/en-us/windows/win32/api/inputscope/ne-inputscope-inputscope) を取得し、許可した通常欄だけに限定する。範囲不明、パスワード、PIN、機密指定、選択中、キャレットの予期しない移動は素通しにする。[StartComposition](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfcontextcomposition-startcomposition) で開始し、同じ未確定範囲の書換えと終了を扱う。入力欄を特定できない場合に変換を開始しないため、アプリによっては変換できない可能性がある。

- Linux から `x86_64-pc-windows-gnu` 向けの Rust 検査、静的ライブラリ生成、COFF の5関数の存在を確認。Windows SDK 10.0.19041.0 の型定義も照合した。これは MSVC 用の DLL の動作確認を含まない。
- この環境には対象の MinGW リンカー・ランタイム一式がなく、Windows 版 CLI の最終リンクを確認できなかった。WSL から Windows プロセスを起動できず、TSF の C++ コンパイルと実行は未確認。
- 未実装は COM テキストサービス本体、キー通知・フォーカス・終了通知を結ぶシンク、キーボード配列に沿ったキー変換、アプリ除外設定、候補 UI、登録と解除、インストーラー。統合時は [Mozc の TSF 実装](https://github.com/google/mozc/blob/master/src/win32/tip/tip_text_service.cc) をライフサイクルの参照に使う。

Windows の x64 Native Tools 開発者コマンドプロンプト用に [構文と構造体を検査するファイル](../native/windows/check.cpp) を用意した。次は実機での検証手順であり、この環境での実行結果には含めない。

```bat
cargo test --locked --offline --workspace --all-targets
cargo build --release --locked --offline --workspace
cl /std:c++17 /utf-8 /EHsc /W4 /Zs /Inative/include native/windows/check.cpp
```

## macOS

[InputMethodKit 試作](../native/macos/Uchitsugi.m) では [IMKInputController](https://developer.apple.com/documentation/inputmethodkit/imkinputcontroller) から打鍵を受け、未確定を setMarkedText、確定を insertText で反映する。入力の許可判定、修飾キー、他の未確定範囲、選択範囲、フォーカス離脱を処理する。[Secure Event Input](https://developer.apple.com/library/archive/technotes/tn2150/_index.html) と [Info.plist](../native/macos/Info.plist) の除外アプリを確認する。初期の除外例は Terminal、iTerm2、Ghostty。全アプリで機密欄を判別できる保証はない。

[ビルドスクリプト](../native/macos/build.sh) は macOS SDK のある環境でローカル試験用の `target/Uchitsugi.app` を作る。Linux ではシェルの構文と plist の読み取り・コントローラ名だけを確認した。Objective-C のビルド、アプリの起動、登録、権限、署名、公証、配布、復旧は未確認。[Mozc の IMK コントローラ](https://github.com/google/mozc/blob/master/src/mac/mozc_imk_input_controller.mm) を比較対象とする。

```sh
sh native/macos/build.sh
```

## 実機試験の順序

両 OS で、テスト用ユーザーに限定して標準 IME へ戻せることを先に確認する。インストール、入力ソース選択、K01〜K08、無効化、標準 IME 復帰、アンインストール、再起動後の残存確認までを一組として記録する。アプリ名・版、OS・配列、欄の判別結果、未確定の位置、確定回数、画面到達時間、通信・ファイル操作の概要を合成入力で検証する。

| アプリ・欄 | Windows | macOS | 特に確認する挙動 |
|---|---|---|---|
| メモ帳・テキストエディット | 未試験 | 未試験 | 文中の挿入・取消・絵文字・カーソル移動 |
| Edge / Chrome / Safari の通常欄と送信欄 | 未試験 | 未試験 | 最初の Enter が送信にならないこと |
| パスワード欄・プライベート欄 | 未試験 | 未試験 | 打鍵をエンジンに渡さず候補を破棄すること |
| VS Code のコード・コメント・チャット | 未試験 | 未試験 | 欄ごとの区別、明示的な原文・文章切替 |
| Terminal・統合ターミナル・WSL | 未試験 | 未試験 | コマンドを保護し明示した日本語入力を許すこと |

端末のプロンプト記号だけを用途判定に使わない。判別不能なアプリはバージョンごとに記録し、アプリ除外・手動切替と組み合わせる。現時点の判別不能アプリ一覧は実機試験待ち。

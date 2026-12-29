# 試験データの扱い

- `cases.json` と `baseline.mjs` は同梱版を維持する。`starter.sha256` で試作・期待値・辞書・仕様も照合する。
- `cases.rs` が新エンジンに印字可能な ASCII を1打ずつ送り、途中での原文・カーソル・確定の有無と最後の確定文字列を検査する。独立したケースの失敗は ID とともに出す。
- `additional.tsv` は追加の合成例。3列は ID、打鍵列、期待値。期待値の `=` は原文の維持を表す。全件を文章モードで試す。初回測定後に開発へ使ったため、汎用精度の推定には用いない。
- `validation.tsv` は追加の60件。初回測定とその後の改善を分け、`examples/evaluate.rs` で不一致 ID とともに報告する。実行時の辞書に取り込まない。
- `composition.rs` と `editing.rs` は操作と状態遷移を検査する。`guards.rs` は誤補正、保護範囲、ローマ字の回帰試験。`cli.rs` は実プロセスのテスト。
- `ScreenTest.java` と `terminal.py` はデモ画面、`native.cpp` は Linux での C ABI の確認用。描画、遅延、アプリ間の互換性は環境ごとに分けて記録する。

追試はプロジェクト直下で `cargo test --locked --offline --workspace --all-targets`。画面試験を含めた手順は [README](../README.md) を参照。

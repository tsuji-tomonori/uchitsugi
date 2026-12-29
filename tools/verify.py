#!/usr/bin/env python3
"""Reproduce the development checks without downloading anything."""
import argparse
import hashlib
import os
from pathlib import Path
import platform
import plistlib
import subprocess
import sys
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
os.chdir(ROOT)


def run(*command):
    print("+", *command, flush=True)
    subprocess.run(command, check=True)


def cargo(command, *args):
    run("cargo", command, "--offline", "--locked", *args)


def originals():
    starter = Path("uchitsugi-ime-starter.zip")
    for row in Path("tests/starter.sha256").read_text().splitlines():
        digest, name = row.split()
        data = Path(name).read_bytes()
        if digest != hashlib.sha256(data).hexdigest():
            raise SystemExit("同梱ファイルの変更を検出 " + name)
        if starter.exists():
            with zipfile.ZipFile(starter) as archive:
                if data != archive.read("uchitsugi-ime/" + name):
                    raise SystemExit("スターターと一致しません " + name)
    print("試作・辞書・期待値・仕様・比較スクリプトの照合 OK", flush=True)


def check_gui(bench, restrict_hosts):
    Path("target/gui").mkdir(parents=True, exist_ok=True)
    run("javac", "--release", "17", "-encoding", "UTF-8", "-Xlint:all", "-d", "target/gui",
        "tools/Uchitsugi.java", "tests/ScreenTest.java", "tests/ScreenLatency.java")
    java = ["java", "-Djava.awt.headless=true", "-cp", "target/gui"]
    run(*java, "ScreenTest")
    if restrict_hosts:
        run("target/offline-hosts", "--unavailable", *java, "ScreenTest")
    if bench:
        run(*java, "ScreenLatency")


def check_windows_rust():
    triple = "x86_64-pc-windows-gnu"
    cargo("check", "--workspace", "--all-targets", "--target", triple)
    cargo("build", "--release", "-p", "uchitsugi-native", "--target", triple)
    archive = "target/" + triple + "/release/libuchitsugi_native.a"
    result = subprocess.run(["llvm-nm", "--no-llvm-bc", "-g", "--defined-only", archive],
                            text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if result.returncode:
        raise SystemExit(result.stderr)
    for name in ("create", "destroy", "focus", "prepare", "candidate", "resolve"):
        if " T uchi_" + name + "\n" not in result.stdout:
            raise SystemExit("Windows用ライブラリに関数がありません " + name)
    print("Windows GNU x64 用ライブラリの6関数を確認。TSFの実行試験は別途必要です。")


def main():
    parser = argparse.ArgumentParser(description="打継の開発用試験を再現します")
    parser.add_argument("--bench", action="store_true", help="変換・画面描画・誤打の集計を実行")
    parser.add_argument("--windows-gnu", action="store_true", help="Windows向けRust静的ライブラリも検査")
    parser.add_argument("--cs-doc", type=Path, help="cs-doc のローカルチェックアウトと見出しを照合")
    parser.add_argument("--mozc-source", type=Path, help="固定した Mozc ソースと抽出済み語彙を照合")
    parser.add_argument("--mozc-converter", type=Path, help="試験用 converter_main で合成例を比較")
    args = parser.parse_args()
    originals()
    if args.cs_doc:
        run(sys.executable, "tools/check_cs_doc.py", str(args.cs_doc))
    if args.mozc_source:
        run(sys.executable, "tools/mozc_lexicon.py", str(args.mozc_source))
    run(sys.executable, "tools/notices.py")
    run(sys.executable, "tests/sbom.py")
    run("node", "tests/baseline.mjs")
    run("cargo", "fmt", "--all", "--", "--check")
    cargo("clippy", "--workspace", "--all-targets", "--", "-D", "warnings")
    cargo("test", "--workspace", "--all-targets", "--", "--test-threads=1")
    cargo("test", "-p", "uchitsugi", "--test", "cases", "--", "--nocapture", "--test-threads=1")
    cargo("test", "-p", "uchitsugi", "--lib", "--", "--nocapture")
    cargo("test", "-p", "uchitsugi", "--test", "workday", "--", "--nocapture", "--test-threads=1")
    converter = [str(args.mozc_converter.resolve())] if args.mozc_converter else []
    cargo("run", "--example", "mozc_probe", "--", "--compare", *converter)
    cargo("build", "--release", "--workspace")
    restrict_hosts = sys.platform == "linux" and platform.machine() == "x86_64"
    if os.name == "posix":
        run(sys.executable, "tests/terminal.py", *(["--bench"] if args.bench else []))
        run("sh", "-n", "native/macos/build.sh")
        run("sh", "-n", "native/macos/test-image.sh")
    version = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    for file, executable in [("Info", "Uchitsugi"), ("Setup", "Setup")]:
        bundle = plistlib.loads(Path(f"native/macos/{file}.plist").read_bytes())
        if (bundle["CFBundleShortVersionString"] != version
                or bundle["CFBundleExecutable"] != executable):
            raise SystemExit(f"{file}.plist の版番号またはアプリ名が一致しません")
        if file == "Info" and (bundle["InputMethodServerControllerClass"] != "UchitsugiController"
                              or bundle["TISInputSourceID"] != bundle["CFBundleIdentifier"]):
            raise SystemExit("InputMethodKit のコントローラー名・入力ソース ID が不一致です")
    if f"AppVersion={version}" not in Path("native/windows/setup.iss").read_text(encoding="utf-8").splitlines():
        raise SystemExit("Windows セットアップの版番号が一致しません")
    if sys.platform == "linux":
        run("c++", "-std=c++17", "-Wall", "-Wextra", "-Werror", "-Inative/include",
            "tests/native.cpp", "target/release/libuchitsugi_native.a",
            "-ldl", "-lpthread", "-lm", "-o", "target/native-test")
        run("target/native-test")
        if restrict_hosts:
            cargo("run", "--release", "--example", "offline")
            run("cc", "-std=c11", "-Wall", "-Wextra", "-Werror", "-o", "target/offline-hosts",
                "tests/offline_hosts.c")
            run("target/offline-hosts", "--strict", "target/release/uchitsugi", "--trace", "lamdba")
            run("target/offline-hosts", "--strict", "target/native-test")
            run("target/offline-hosts", "--strict", sys.executable, "-B", "tests/terminal.py")
    if args.windows_gnu:
        check_windows_rust()
    if args.bench:
        cargo("run", "--release", "--example", "evaluate", "--", "--verbose", "--check")
    check_gui(args.bench, restrict_hosts)
    print("開発用試験が完了しました。OS 別の登録・削除試験は Desktop ワークフローで確認してください。")


if __name__ == "__main__":
    main()

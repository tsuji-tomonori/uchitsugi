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
    for name in ("create", "destroy", "focus", "prepare", "resolve"):
        if " T uchi_" + name + "\n" not in result.stdout:
            raise SystemExit("Windows用ライブラリに関数がありません " + name)
    print("Windows GNU x64 用ライブラリの5関数を確認。TSFの実行試験は別途必要です。")


def main():
    parser = argparse.ArgumentParser(description="打継の開発用試験を再現します")
    parser.add_argument("--bench", action="store_true", help="変換・画面描画・誤打の集計を実行")
    parser.add_argument("--windows-gnu", action="store_true", help="Windows向けRust静的ライブラリも検査")
    args = parser.parse_args()
    originals()
    run("node", "tests/baseline.mjs")
    run("cargo", "fmt", "--all", "--", "--check")
    cargo("clippy", "--workspace", "--all-targets", "--", "-D", "warnings")
    cargo("test", "--workspace", "--all-targets", "--", "--test-threads=1")
    cargo("test", "-p", "uchitsugi", "--test", "cases", "--", "--nocapture", "--test-threads=1")
    cargo("test", "-p", "uchitsugi", "--lib", "registered_readings", "--", "--nocapture")
    cargo("build", "--release", "--workspace")
    restrict_hosts = sys.platform == "linux" and platform.machine() == "x86_64"
    if os.name == "posix":
        run(sys.executable, "tests/terminal.py", *(["--bench"] if args.bench else []))
        run("sh", "-n", "native/macos/build.sh")
    with open("native/macos/Info.plist", "rb") as src:
        if plistlib.load(src).get("InputMethodServerControllerClass") != "UchitsugiController":
            raise SystemExit("InputMethodKitのコントローラ名を確認してください")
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
        cargo("run", "--release", "--example", "evaluate", "--", "--verbose")
    check_gui(args.bench, restrict_hosts)
    print("開発用試験が完了しました。両OSの入力ソースとMozc実体は別試験です。")


if __name__ == "__main__":
    main()

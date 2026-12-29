#!/usr/bin/env python3
"""Local terminal demo for Linux/macOS. All conversion is done by the Rust CLI."""
import contextlib
import json
import os
from pathlib import Path
import select
import shutil
import subprocess
import sys
import termios
import tty
import unicodedata

ROOT = Path(__file__).resolve().parents[1]
ESCAPES = {
    b"[D": "Left", b"[C": "Right", b"[H": "Home", b"[F": "End",
    b"[3~": "Delete", b"[21~": "F10", b"OQ": "short", b"OR": "fix",
    b"[Z": "unlock", b"[A": "previous", b"[B": "next",
    b"[12~": "short", b"[13~": "fix", b"[200~": "paste",
}


@contextlib.contextmanager
def display():
    old = termios.tcgetattr(0)
    try:
        tty.setraw(0)
        print("\033[?1049h\033[?25l\033[?2004h", end="", flush=True)
        yield
    finally:
        termios.tcsetattr(0, termios.TCSADRAIN, old)
        print("\033[?2004l\033[?25h\033[?1049l", end="", flush=True)


def keypress():
    first = os.read(0, 1)
    if not first or first in (b"\x03", b"\x04"):
        return "quit"
    if first != b"\x1b":
        if b" " <= first <= b"~":
            return first.decode()
        return {b"\r": "Enter", b"\n": "Enter", b"\x7f": "Backspace",
                b"\x08": "Backspace", b"\t": "choose", b"\x12": "F10"}.get(first)
    seq = b""
    while len(seq) < 16 and select.select([0], [], [], 0.04)[0]:
        char = os.read(0, 1)
        if not char:
            break
        seq += char
        if len(seq) > 1 and b"@" <= char <= b"~":
            break
    return ESCAPES.get(seq) if seq else "Escape"


def paste():
    data = bytearray()
    end = b"\x1b[201~"
    while not data.endswith(end):
        item = os.read(0, 1)
        if not item:
            break
        data.extend(item)
    return data.removesuffix(end).decode("utf-8", "replace")


def tail(value, width):
    """Show the end of a line, never send pasted control codes to the terminal."""
    chars = []
    for c in reversed(value):
        if not c.isprintable():
            c = " " if c.isspace() else "�"
        width -= 2 if unicodedata.east_asian_width(c) in "WF" else 1
        if width < 0:
            break
        chars.append(c)
    return "".join(reversed(chars))


def candidates(view):
    return [i for i, s in enumerate(view["segments"]) if len(s["choices"]) > 1]


def paint(left, view, index):
    width = max(10, shutil.get_terminal_size().columns - 5)
    opt = view["options"]
    mode = "原文" if opt["raw"] else "ライブ変換"
    mode += " ・ " + ("短縮名" if opt["short"] else "正式名")
    mode += " ・ 補正" + ("オン" if opt["fix"] else "オフ")
    raw = view["raw"]
    pos = view["cursor"]
    key_line = raw[:pos] + "│" + raw[pos:]
    line = left.rsplit("\n", 1)[-1] + view["preedit"]
    line = tail(line, width) if line else "半角英数で入力してください"
    picks = candidates(view)
    choice = "候補のある文節を ↑ ↓ で選択"
    if picks:
        segment = view["segments"][picks[index]]
        choice = ("固定  " if segment["locked"] else "候補  ") + " ／ ".join(segment["choices"])
    lines = [
        "\033[1;36m打継  /  Uchitsugi\033[0m    " + mode,
        "", "\033[1m" + line + "\033[0m", "",
        "打鍵  " + tail(key_line, width - 6),
        tail(choice, width), "",
        "Enter 確定   Esc 取消   ← → 移動   ↑ ↓ 文節   Tab 選択   Shift+Tab 解除",
        "F2 短縮名   F3 補正   F10 / Ctrl+R 原文   Ctrl+C 終了",
    ]
    print("\033[H\033[2J" + "\r\n".join("  " + s for s in lines), end="", flush=True)


def main():
    if not (sys.stdin.isatty() and sys.stdout.isatty()):
        raise SystemExit("端末で実行してください。")
    engine = ROOT / "target/release/uchitsugi"
    if not engine.is_file():
        raise SystemExit("先に cargo build --release --locked を実行してください。")
    with subprocess.Popen([engine, "--json"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, encoding="utf-8") as proc, display():
        def send(op, **fields):
            print(json.dumps(dict(op=op, **fields)), file=proc.stdin, flush=True)
            return json.loads(proc.stdout.readline())

        view = send("focus", context="prose")
        left, index = "", -1
        while True:
            paint(left, view, index)
            key = keypress()
            if key == "quit":
                break
            if not key:
                continue
            if key == "paste":
                view = send("paste")
                left += (view["commit"] or "") + paste()
                index = -1
            elif key in ("short", "fix"):
                options = view["options"]
                options[key] = not options[key]
                view = send("options", **options)
                index = -1
            elif key in ("previous", "next", "choose", "unlock"):
                picks = candidates(view)
                if not picks:
                    continue
                if key in ("previous", "next"):
                    index = (index + (1 if key == "next" else -1)) % len(picks)
                else:
                    segment = picks[index]
                    event = dict(revision=view["revision"], segment=segment)
                    if key == "choose":
                        # The selected choice is moved to the front by the session.
                        view = send("choose", choice=1, **event)
                    else:
                        view = send("unlock", **event)
            else:
                index = -1
                view = send("key", key=key)
                if view["commit"] is not None:
                    left += view["commit"]
                elif key == "Enter" and not view["handled"]:
                    left += "\n"
            # This demo is a single-line scratchpad. Only the current line stays in memory.
            left = left.rsplit("\n", 1)[-1]


if __name__ == "__main__":
    main()

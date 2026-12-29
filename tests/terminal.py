"""Exercise the real local terminal screen, including its keyboard decoder."""
import math
import os
import select
import subprocess
import sys
import time
from pathlib import Path

root = Path(__file__).resolve().parents[1]
master, slave = os.openpty()
proc = subprocess.Popen([sys.executable, "tools/live.py"], cwd=root, stdin=slave, stdout=slave,
                        env={**os.environ, "COLUMNS": "160"})
os.close(slave)


def check(keys, expected):
    if keys:
        os.write(master, keys)
    data = b""
    limit = time.monotonic() + 10
    while expected.encode() not in data:
        if time.monotonic() > limit:
            raise AssertionError((keys, expected, data[-800:]))
        if select.select([master], [], [], 0.1)[0]:
            data += os.read(master, 32768)
    return data


def latency():
    # Await a complete redraw over the pseudo-terminal, not just an echo.
    for text, repeat in [
        ("lambdades3nifairuwohozonsuru", 10),
        ("lambdadedynamodbkarade-tawoshutokushi,cloudwatchniroguwoshutsuryokusuru.", 5),
    ]:
        times = []
        for _ in range(repeat):
            for i, key in enumerate(text):
                before = time.perf_counter_ns()
                data = check(key.encode(), "Ctrl+C 終了")
                times.append((time.perf_counter_ns() - before) / 1e6)
                assert (text[:i+1] + "│").encode() in data
            check(b"\r", "Ctrl+C 終了")
            check(b"\r", "Ctrl+C 終了")
        times.sort()
        stats = [times[math.ceil(len(times)*p/100) - 1] for p in (50, 95, 99)]
        print(f"疑似端末 {len(text)}打 × {repeat}回  p50 {stats[0]:.2f} / "
              f"p95 {stats[1]:.2f} / p99 {stats[2]:.2f} ms")


try:
    check(b"", "Ctrl+C 終了")
    if "--bench" in sys.argv:
        latency()
    check(b"lamb", "lamb│")
    check(b"da", "AWS Lambda")
    check(b"de", "AWS Lambdaで")
    check(b"\x7f", "lambdad│")
    check(b"es3ni", "AWS LambdaでAmazon S3に")
    check(b"\x1b[21~", "原文")
    check(b"\x12", "AWS LambdaでAmazon S3に")
    check(b"\r", "候補のある文節")
    check(b"\x1b[200~Lamdba\x1b[201~", "AWS LambdaでAmazon S3にLamdba")
    check(b"\r", "半角英数")
    check(b"lamdba", "AWS Lambda")
    check(b"\t", "固定  Lambda")
    check(b"\t", "固定  lamdba")
    check(b"de", "lamdbaで")
    check(b"\x1b", "半角英数")
    os.write(master, b"\x03")
    assert proc.wait(timeout=5) == 0
    print("端末画面 OK（打鍵、削除、F10、確定、貼り付け、候補の固定、取消）")
finally:
    if proc.poll() is None:
        proc.terminate()
        proc.wait(timeout=5)
    os.close(master)

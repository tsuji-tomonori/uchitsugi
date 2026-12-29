#!/usr/bin/env python3
"""Build a reproducible source archive. Only reviewed paths enter the archive."""
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
NAME = "uchitsugi-ime-phase1-offline.zip"
FILES = """
.gitignore Cargo.toml Cargo.lock build.rs README.md UCHITSUGI.md
data/aws.json data/aws-sources.tsv data/english.txt data/japanese.tsv
data/technical.tsv data/readings.tsv data/romaji.txt data/verbs.tsv
docs/architecture.md docs/screen.png docs/report.md docs/native.md
examples/evaluate.rs examples/mozc_probe.rs examples/offline.rs
native/Cargo.toml native/include/uchitsugi.h native/src/lib.rs
native/macos/Info.plist native/macos/Uchitsugi.m native/macos/build.sh
native/windows/tsf.hpp native/windows/check.cpp
reference/TechIME-Live.html reference/terms.json
src/convert.rs src/dictionary.rs src/japanese.rs src/kana.rs src/lib.rs
src/main.rs src/protect.rs src/session.rs src/typo.rs src/verbs.rs
tests/README.md tests/ScreenTest.java tests/ScreenLatency.java tests/additional.tsv
tests/baseline.mjs tests/cases.json tests/cases.rs tests/cli.rs tests/composition.rs
tests/editing.rs tests/guards.rs tests/native.cpp tests/offline_hosts.c tests/starter.sha256 tests/terminal.py tests/validation.tsv
tools/live.py tools/Uchitsugi.java tools/package.py tools/verify.py
""".split()
CONFIG = b"""[net]
offline = true

[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "vendor"
"""


def add(archive, name, data, mode=0o644):
    info = zipfile.ZipInfo("uchitsugi-ime/" + name, (2026, 12, 29, 0, 0, 0))
    info.create_system = 3
    info.external_attr = (0o100000 | mode) << 16
    archive.writestr(info, data, compress_type=zipfile.ZIP_DEFLATED, compresslevel=7)


def main():
    os.chdir(ROOT)
    Path("target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir="target") as work:
        vendor = Path(work, "vendor")
        subprocess.run(["cargo", "vendor", "--offline", "--locked", "--versioned-dirs", str(vendor)],
                       check=True, stdout=subprocess.DEVNULL)
        temp = Path(work, NAME)
        with zipfile.ZipFile(temp, "w") as archive:
            for name in sorted(FILES):
                src = Path(name)
                if src.is_symlink() or src.resolve() != ROOT / name:
                    raise ValueError(name)
                add(archive, name, src.read_bytes(), 0o755 if name.endswith((".py", ".sh")) else 0o644)
            add(archive, ".cargo/config.toml", CONFIG)
            for file in sorted(vendor.rglob("*")):
                if file.is_symlink():
                    raise ValueError(file)
                if file.is_file():
                    add(archive, file.relative_to(work).as_posix(), file.read_bytes())
        with zipfile.ZipFile(temp) as archive:
            if archive.testzip() is not None:
                raise ValueError("ZIPの整合性エラー")
        temp.replace(NAME)
    digest = hashlib.sha256(Path(NAME).read_bytes()).hexdigest()
    print(f"{digest}  {NAME}")


if __name__ == "__main__":
    main()

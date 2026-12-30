#!/usr/bin/env python3
"""Build a reproducible source archive. Only reviewed paths enter the archive."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
import zipfile

import sbom

ROOT = Path(__file__).resolve().parents[1]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
NAME = f"uchitsugi-ime-{VERSION}-offline.zip"
FILES = """
.gitattributes
.github/workflows/desktop.yml .github/workflows/dictionaries.yml
.gitignore Cargo.lock Cargo.toml README.md UCHITSUGI.md build.rs
data/aws-sources.tsv data/aws.json data/cloud.tsv data/cloud-typos.tsv data/cs-doc.tsv data/english.txt
data/japanese.tsv
data/mozc/LICENSE data/mozc/general.tsv data/mozc/source.sha256
data/readings.tsv data/related.tsv data/renames.tsv data/romaji.txt data/standards.tsv
data/technical.tsv data/verbs.tsv
docs/architecture.md docs/native.md docs/report.md docs/screen.png docs/verification.md docs/vocabulary.md
examples/browser.rs examples/evaluate.rs examples/mozc_probe.rs examples/offline.rs
native/Cargo.toml
native/include/uchitsugi.h
native/macos/AppTest.inc native/macos/Icon.m native/macos/Info.plist native/macos/Setup.m
native/macos/Setup.plist native/macos/SetupTest.inc native/macos/Uchitsugi.m
native/macos/WebTest.inc native/macos/build.sh native/macos/macOS.txt native/macos/test-image.sh
native/src/lib.rs
native/windows/build.cmd native/windows/candidates.hpp native/windows/check.cpp native/windows/fixture.hpp
native/windows/icon.ps1 native/windows/keyboard.hpp native/windows/profile.hpp
native/windows/registration.cpp native/windows/resources.rc native/windows/service.cpp
native/windows/settings.cpp native/windows/setup.iss native/windows/smoke.cpp
native/windows/test-install.ps1 native/windows/textstore.hpp native/windows/tsf.hpp
native/windows/uchitsugi.def native/windows/windows.txt
reference/TechIME-Live.html reference/terms.json
src/catalog.rs src/compiler.rs src/convert.rs src/dictionary.rs src/japanese.rs src/kana.rs
src/lexicon.rs src/lib.rs src/main.rs src/protect.rs src/session.rs src/typo.rs src/verbs.rs
tests/README.md tests/ScreenLatency.java tests/ScreenTest.java tests/additional.tsv
tests/baseline.mjs tests/browser.mjs tests/chrome.mjs tests/cases.json tests/cases.rs tests/cli.rs tests/composition.rs
tests/development.tsv tests/editing.rs tests/engineering.tsv tests/glossary.rs tests/guards.rs tests/japanese.tsv tests/native.cpp tests/offline_hosts.c tests/services.tsv
tests/mixed.tsv tests/numbers.tsv tests/operations.tsv tests/sbom.py tests/starter.sha256 tests/terminal.py tests/validation.tsv tests/workday.rs
tests/workday.tsv
tests/windows/Editor.cs tests/windows/build.cmd tests/windows/profile.cpp
tools/Uchitsugi.java tools/browser.py tools/check_cs_doc.py tools/live.py tools/mozc_lexicon.py
tools/notices.py tools/package.py tools/sbom.py tools/try.html tools/verify.py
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


def verify(archive):
    """Test only the contents of our newly built archive, outside the checkout."""
    with tempfile.TemporaryDirectory() as tmp:
        archive.extractall(tmp)
        source = Path(tmp, "uchitsugi-ime")
        env = dict(os.environ, CARGO_HOME=str(Path(tmp, "empty-cargo")),
                   CARGO_TARGET_DIR=str(Path(tmp, "target")), CARGO_NET_OFFLINE="true")
        env.pop("UCHITSUGI_ORG_TERMS", None)
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--offline", "--locked", "--format-version=1"],
            cwd=source, env=env))
        for crate in metadata["packages"]:
            expected = source / "vendor" if crate["source"] else source
            if not Path(crate["manifest_path"]).resolve().is_relative_to(expected.resolve()):
                raise ValueError(f"Unexpected build input: {crate['name']}")
        subprocess.run([sys.executable, "tools/notices.py"], cwd=source, env=env, check=True)
        subprocess.run([sys.executable, "tests/sbom.py"], cwd=source, env=env, check=True)
        if (source / sbom.FILENAME).read_bytes() != (source / "target/notices" / sbom.FILENAME).read_bytes():
            raise ValueError("SBOM differs after rebuilding from vendored sources")
        subprocess.run(["cargo", "test", "--workspace", "--all-targets", "--offline", "--locked"],
                       cwd=source, env=env, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="展開して空の Cargo キャッシュで試験")
    parser.add_argument("--check-git", action="store_true", help="追跡ファイルと許可リストを照合")
    args = parser.parse_args()
    os.chdir(ROOT)
    if len(FILES) != len(set(FILES)):
        raise ValueError("Duplicate archive entry")
    if args.check_git:
        tracked = set(subprocess.check_output(["git", "ls-files", "-z"]).decode().split("\0")[:-1])
        if tracked != set(FILES):
            raise ValueError(f"Review archive allowlist: {sorted(tracked ^ set(FILES))}")
    subprocess.run([sys.executable, "tools/notices.py"], check=True)
    Path("target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir="target") as work:
        vendor = Path(work, "vendor")
        subprocess.run(["cargo", "vendor", "--offline", "--locked", "--versioned-dirs", str(vendor)],
                       check=True, stdout=subprocess.DEVNULL)
        temp = Path(work, NAME)
        with zipfile.ZipFile(temp, "w") as archive:
            for name in sorted(FILES):
                src = Path(name)
                if (src.is_absolute() or src.is_symlink() or src.resolve() != ROOT / name
                        or src.parts[0] in {"private", "target", "vendor", "dist", ".git", ".aws"}):
                    raise ValueError(name)
                add(archive, name, src.read_bytes(), 0o755 if name.endswith((".py", ".sh")) else 0o644)
            add(archive, ".cargo/config.toml", CONFIG)
            add(archive, sbom.FILENAME, (ROOT / "target/notices" / sbom.FILENAME).read_bytes())
            for file in sorted(vendor.rglob("*")):
                if file.is_symlink():
                    raise ValueError(file)
                if file.is_file():
                    add(archive, file.relative_to(work).as_posix(), file.read_bytes())
        with zipfile.ZipFile(temp) as archive:
            if archive.testzip() is not None:
                raise ValueError("ZIPの整合性エラー")
            if args.verify:
                verify(archive)
        temp.replace(NAME)
    digest = hashlib.sha256(Path(NAME).read_bytes()).hexdigest()
    checksum = f"{digest}  {NAME}\n"
    Path(NAME + ".sha256").write_bytes(checksum.encode("ascii"))
    print(checksum, end="")


if __name__ == "__main__":
    main()

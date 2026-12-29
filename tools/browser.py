#!/usr/bin/env python3
"""Embed the offline WebAssembly trial in one local HTML file."""
import base64
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys

import sbom

ROOT = Path(__file__).resolve().parents[1]
TRIPLE = "wasm32-unknown-unknown"
OUT = ROOT / "dist" / "web"


def main():
    if os.environ.get("UCHITSUGI_ORG_TERMS"):
        raise SystemExit("社内辞書が指定されています。公開用の体験版には同梱できません。")
    os.chdir(ROOT)
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target"),
               CARGO_PROFILE_RELEASE_STRIP="symbols")
    subprocess.run(["cargo", "build", "--offline", "--locked", "--target", TRIPLE,
                    "--release", "--example", "browser"], env=env, check=True)
    subprocess.run([sys.executable, "tools/notices.py"], check=True)
    module = Path("target", TRIPLE, "release", "examples", "browser.wasm").read_bytes()
    if not module.startswith(b"\x00asm\x01\x00\x00\x00"):
        raise ValueError("Invalid WebAssembly module")
    template = Path("tools/try.html").read_bytes()
    location = b'id="binary">'
    if template.count(location) != 1:
        raise ValueError("Missing unique binary slot")
    html = template.replace(location, location + base64.b64encode(module))
    # Restrict the generated trial to exactly its embedded script.
    script = html.split(b"<script>", 1)[1].split(b"</script>", 1)[0]
    digest = base64.b64encode(hashlib.sha256(script).digest())
    html = html.replace(b"script-src 'unsafe-inline'", b"script-src 'sha256-" + digest + b"'")
    OUT.mkdir(exist_ok=True, parents=True)
    trial = OUT / "Uchitsugi.html"
    trial.write_bytes(html)
    checksum = hashlib.sha256(html).hexdigest() + "  " + trial.name
    (OUT / (trial.name + ".sha256")).write_bytes((checksum + "\n").encode("ascii"))
    notices = OUT / "NOTICES"
    notices.mkdir(exist_ok=True)
    for name in [sbom.FILENAME, "THIRD-PARTY.txt", "Mozc-LICENSE.txt", "dependencies.json", "COPYRIGHT-library.html"]:
        source = Path("target/notices", name)
        if source.is_file():
            shutil.copyfile(source, notices / name)
        elif name != "COPYRIGHT-library.html":
            raise FileNotFoundError(source)
    print(f"WebAssembly {len(module)} bytes, HTML {len(html)} bytes")
    print(checksum)


if __name__ == "__main__":
    main()

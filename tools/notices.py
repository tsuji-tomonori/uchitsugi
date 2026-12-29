#!/usr/bin/env python3
"""Collect third-party notices and a dependency manifest from locked local sources."""
from pathlib import Path
import hashlib
import json
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target" / "notices"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    packages = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    versions = {(dep["name"], dep["version"]): dep for dep in packages}
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--format-version=1", "--offline", "--locked"], cwd=ROOT)
    notices = ["Uchitsugi IME | Rust dependencies (including build and test dependencies)"]
    manifest = []
    for crate in sorted(json.loads(metadata)["packages"], key=lambda c: c["id"]):
        if crate["source"] is None:
            continue
        name, version = crate["name"], crate["version"]
        locked = versions[name, version]
        path = Path(crate["manifest_path"]).parent
        licenses = sorted(f for f in path.iterdir() if f.is_file() and
                          f.name.startswith(("LICENSE", "NOTICE", "COPY", "UNLICENSE")))
        if not licenses or not crate["license"]:
            raise ValueError(f"Missing license for {name}")
        notices.append(f"===== {name} {version} ({crate['license']}) =====")
        for file in licenses:
            notices.extend([file.name, file.read_text(encoding="utf-8")])
        manifest.append({
            "name": name, "version": version, "license": crate["license"],
            "source": locked["source"], "sha256": locked["checksum"],
            "dependencies": locked.get("dependencies", []),
        })
    if len(manifest) != sum("source" in p for p in packages):
        raise ValueError("Dependency inventory does not match Cargo.lock")
    rustc = subprocess.check_output(["rustc", "-Vv"], text=True).splitlines()
    docs = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    copyright_file = docs / "share/doc/rust/COPYRIGHT-library.html"
    if copyright_file.is_file():
        (OUT / copyright_file.name).write_bytes(copyright_file.read_bytes())
    else:
        notices.append("Rust standard library https://doc.rust-lang.org/std/index.html#license")
    inventory = {"rustc": rustc, "cargo_lock_sha256": hashlib.sha256(
        (ROOT / "Cargo.lock").read_bytes()).hexdigest(), "packages": manifest}
    (OUT / "dependencies.json").write_text(
        json.dumps(inventory, indent=2) + "\n", encoding="utf-8")
    (OUT / "THIRD-PARTY.txt").write_text("\n\n".join(notices), encoding="utf-8")
    print(f"Collected notices for {len(manifest)} crates")


if __name__ == "__main__":
    main()

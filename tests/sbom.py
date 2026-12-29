"""Validate the source SBOM without fetching licenses or external schemas."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
raw = (ROOT / "target/notices/uchitsugi.cdx.json").read_bytes()
bom = json.loads(raw)
assert bom["bomFormat"] == "CycloneDX" and bom["specVersion"] == "1.6"
assert b"file://" not in raw and b"private/" not in raw and str(ROOT).encode() not in raw
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--offline", "--locked", "--format-version=1"], cwd=ROOT))
components = {item["bom-ref"]: item for item in bom["components"]}
assert len(components) == len(bom["components"])
graph = {item["ref"]: item["dependsOn"] for item in bom["dependencies"]}
assert len(graph) == len(bom["dependencies"])
assert set(graph) == set(components) | {bom["metadata"]["component"]["bom-ref"]}
crates = [package for package in metadata["packages"] if package["source"]]
libraries = [item for item in components.values() if item["type"] == "library"]
assert len(libraries) == len(metadata["packages"])
for crate in crates:
    item = components[f"pkg:cargo/{crate['name']}@{crate['version']}"]
    assert item["licenses"] == [{"expression": crate["license"]}]
    assert item["hashes"][0]["alg"] == "SHA-256" and len(item["hashes"][0]["content"]) == 64
data = {entry["name"]: entry for entry in components.values() if entry["type"] == "data"}
core = next(item for item in libraries if item["name"] == "uchitsugi")
assert {"reference/terms.json", "data/cs-doc.tsv", "data/cloud.tsv",
        "data/standards.tsv", "data/related.tsv", "data/mozc/general.tsv"} <= set(data)
for name, item in data.items():
    path = (ROOT / name).resolve()
    assert path.is_relative_to(ROOT) and path.parts[len(ROOT.parts)] in {"data", "reference"}
    assert item["bom-ref"] in graph[core["bom-ref"]]
    assert item["hashes"] == [{"alg": "SHA-256", "content": hashlib.sha256(path.read_bytes()).hexdigest()}]

# Optional extra check. Use only the reviewed CycloneDX 1.6 JSON Schema.
if len(sys.argv) == 2:
    import jsonschema
    schema = Path(sys.argv[1]).read_bytes()
    assert hashlib.sha256(schema).hexdigest() == "3e92dddbc30cf7f6a02b80f0942b1a4cfd4fb1c26f1dfc4310afa9d613cafb93"
    def offline(uri):
        raise AssertionError(f"External reference not supported: {uri}")
    parsed = json.loads(schema)
    resolver = jsonschema.RefResolver.from_schema(parsed, handlers={"http": offline, "https": offline})
    jsonschema.Draft7Validator(parsed, resolver=resolver).validate(bom)
    print("CycloneDX 1.6 schema OK")
elif len(sys.argv) != 1:
    raise SystemExit("usage: python3 tests/sbom.py [bom-1.6.schema.json]")
print(f"{len(crates)} Cargo dependencies and {len(data)} public data files OK")

"""Deterministic CycloneDX inventory of public dictionary and Cargo inputs."""
import hashlib
import json
from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]
FILENAME = "uchitsugi.cdx.json"
# Do not walk data/, target/ or the user's organization dictionary. Only
# record public inputs used by the compiler and the shipped engine.
DICTIONARIES = """
reference/terms.json data/aws-sources.tsv data/aws.json data/cloud.tsv data/cloud-typos.tsv
data/cs-doc.tsv data/english.txt data/japanese.tsv data/mozc/general.tsv
data/readings.tsv data/related.tsv data/renames.tsv data/romaji.txt
data/standards.tsv data/technical.tsv data/verbs.tsv
""".split()
SOURCES = {
    "data/cs-doc.tsv": "https://github.com/tsuji-tomonori/cs-doc/tree/29ef1cb879fbea69dbc4bf06d0e786517d7b708a",
    "data/mozc/general.tsv": "https://github.com/google/mozc/tree/83e3c2bc7dd937cdfaeefc12dffce68a1e4a58bb/src/data/dictionary_oss",
}


def hashes(checksum):
    return [{"alg": "SHA-256", "content": checksum}]


def build(metadata, locked):
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    application = {
        "type": "application", "bom-ref": "uchitsugi-ime", "name": "Uchitsugi IME", "version": version,
        "description": "Public source inputs including build and test dependencies for all targets.",
        "externalReferences": [{"type": "vcs", "url": "https://github.com/tsuji-tomonori/uchitsugi"}],
    }
    components = {}
    refs = {}
    for package in metadata["packages"]:
        name, number = package["name"], package["version"]
        identifier = f"{name}@{number}"
        component = {"type": "library", "name": name, "version": number}
        if package["source"] is not None:
            record = locked[name, number]
            if package["source"] != record["source"] or "crates.io-index" not in record["source"]:
                raise ValueError(f"Review package source for {identifier}")
            identifier = f"pkg:cargo/{identifier}"
            component.update(purl=identifier, hashes=hashes(record["checksum"]),
                             licenses=[{"expression": package["license"]}])
        # Cargo IDs of workspace packages contain absolute paths. Use only
        # versioned names when writing the public document.
        refs[package["id"]] = identifier
        component["bom-ref"] = identifier
        components[identifier] = component
    if len(refs) != len(components) or len(components) != len(locked):
        raise ValueError("Ambiguous package or Cargo.lock mismatch")
    graph = {
        refs[node["id"]]: [refs[dep] for dep in node["dependencies"]]
        for node in metadata["resolve"]["nodes"]
    }
    graph[application["bom-ref"]] = [refs[key] for key in metadata["workspace_members"]]
    for name in DICTIONARIES:
        path = ROOT / name
        if path.resolve() != path:
            raise ValueError(f"Unexpected dictionary path {name}")
        component = {"type": "data", "bom-ref": name, "name": name,
                     "hashes": hashes(hashlib.sha256(path.read_bytes()).hexdigest())}
        if name in SOURCES:
            component["externalReferences"] = [{"type": "vcs", "url": SOURCES[name]}]
        if name == "data/mozc/general.tsv":
            component["description"] = "Selected word forms. See data/mozc/LICENSE or NOTICES/Mozc-LICENSE.txt."
        components[name] = component
        graph[name] = []
        graph[f"uchitsugi@{version}"].append(name)
    reachable = set()
    work = [application["bom-ref"]]
    while work:
        ref = work.pop()
        if ref not in reachable:
            reachable.add(ref)
            work.extend(graph[ref])
    if reachable != set(graph) or set(graph) != {*components, application["bom-ref"]}:
        raise ValueError("Incomplete dependency graph")
    bom = {
        "$schema": "http://cyclonedx.org/schema/bom-1.6.schema.json",
        "bomFormat": "CycloneDX", "specVersion": "1.6", "version": 1,
        "metadata": {"lifecycles": [{"phase": "pre-build"}], "component": application},
        "components": [components[key] for key in sorted(components)],
        "dependencies": [{"ref": ref, "dependsOn": sorted(deps)}
                         for ref, deps in sorted(graph.items())],
    }
    return (json.dumps(bom, indent=2) + "\n").encode("utf-8")

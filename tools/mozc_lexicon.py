#!/usr/bin/env python3
"""Select common word forms from a fixed, local checkout of Mozc. No downloads."""
import argparse
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data" / "mozc"
SOURCE = "src/data/dictionary_oss"
REVISION = "83e3c2bc7dd937cdfaeefc12dffce68a1e4a58bb"
KANA = re.compile("[ぁ-ゔー]{2,16}")
TEXT = re.compile("[一-龯々ヶぁ-ゔァ-ヴー]{1,16}")
CONTENT = re.compile("[一-龯ァ-ヴ]")


def cost_limit(pos, yomi):
    # Exclude personal names, numbers and grammatical particles. Give
    # technical and everyday particles in our own dictionary precedence.
    if pos[0] == "名詞" and pos[1] in ("一般", "サ変接続", "形容動詞語幹", "副詞可能"):
        return 4500 if len(yomi) == 2 else 5800
    if pos[0] == "名詞" and pos[1:3] == ["固有名詞", "地域"]:
        return 3200
    if pos[0] in ("動詞", "形容詞") and pos[1] == "自立":
        if pos[5] in ("基本形", "連用形", "連用タ接続", "未然形", "連用テ接続", "仮定形"):
            return 3500 if len(yomi) == 2 else 4600
    if pos[0] in ("副詞", "連体詞", "接続詞"):
        return 3600
    return -1


def generate(root):
    # Require every source (including notices and filters) to match the reviewed revision.
    files = {}
    for line in (OUT / "source.sha256").read_text(encoding="utf-8").splitlines():
        digest, name = line.split()
        path = root / name
        if sha256(path.read_bytes()).hexdigest() != digest:
            raise ValueError(f"Input differs from google/mozc@{REVISION}: {name}")
        files[name] = path
    ids = {}
    for line in files[f"{SOURCE}/id.def"].read_text(encoding="utf-8").splitlines():
        number, definition = line.split(" ", 1)
        ids[number] = definition.split(",")
    rules = []
    for line in files[f"{SOURCE}/dictionary_filter.tsv"].read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            rules.append(tuple(map(re.compile, line.split("\t"))))
    terms = defaultdict(dict)
    for i in range(10):
        with files[f"{SOURCE}/dictionary{i:02}.txt"].open(encoding="utf-8") as source:
            for line in source:
                yomi, left, _, score, text, *_ = line.rstrip("\n").split("\t")
                cost = int(score)
                if not 0 <= cost <= cost_limit(ids[left], yomi):
                    continue
                if not (KANA.fullmatch(yomi) and TEXT.fullmatch(text) and CONTENT.search(text)):
                    continue
                if any(k.fullmatch(yomi) and v.fullmatch(text) for k, v in rules):
                    continue
                terms[yomi][text] = min(cost, terms[yomi].get(text, cost))
    rows = []
    count = 0
    for yomi, choices in sorted(terms.items()):
        ordered = sorted(choices, key=lambda v: (choices[v], v))[:5]
        count += len(ordered)
        rows.append("\t".join([yomi, str(choices[ordered[0]]), *ordered]) + "\n")
    print(f"{len(rows)} readings, {count} candidates")
    return {"LICENSE": files["LICENSE"].read_bytes(), "general.tsv": "".join(rows).encode("utf-8")}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help=f"path to google/mozc at {REVISION}")
    parser.add_argument("--write", action="store_true", help="replace the generated files")
    args = parser.parse_args()
    for name, data in generate(args.source).items():
        dest = OUT / name
        if args.write:
            dest.write_bytes(data)
        elif dest.read_bytes() != data:
            raise SystemExit(f"Generated file mismatch: {name}")
        print(sha256(data).hexdigest(), name)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Compare term labels only against an existing cs-doc checkout. No downloads."""
import argparse
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
LABEL = re.compile(r"\\(?:guideterm|keyterm|term|glossary)(?:\[[^\]]*\])?\{([^{}\n]{1,90})\}")


def main():
    parser = argparse.ArgumentParser(description="cs-doc の見出しと章をローカルで照合します")
    parser.add_argument("checkout", type=Path)
    args = parser.parse_args()
    indexed = {}
    for line in (ROOT / "data/cs-doc.tsv").read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        chapters, term, readings = line.split("\t")
        if term in indexed or not readings.strip():
            raise SystemExit(f"重複または読みが未登録 {term}")
        indexed[term] = set(chapters.split(","))
    source = {}
    chapters = args.checkout / "chapters"
    files = sorted(chapters.glob("[0-9][0-9]-*.tex")) + sorted(
        (chapters / "terms").glob("[0-9][0-9].tex"))
    if not files:
        raise SystemExit("chapters/ 以下に対象の TeX がありません")
    for file in files:
        for label in LABEL.findall(file.read_text(encoding="utf-8")):
            term = label.replace(r"\_", "_").replace("$n$", "n")
            source.setdefault(term, set()).add(file.name[:2])
    diff = sorted(k for k in source.keys() | indexed.keys() if source.get(k) != indexed.get(k))
    for key in diff:
        print(key, "cs-doc", sorted(source.get(key, ())), "打継", sorted(indexed.get(key, ())))
    print(f"対象 {len(files)}ファイル、見出し {len(source)}件、辞書 {len(indexed)}件、差分 {len(diff)}件")
    return int(bool(diff))


if __name__ == "__main__":
    raise SystemExit(main())

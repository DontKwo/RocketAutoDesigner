"""Check catalog counts, split files, provenance labels and published numbers against embedded catalogs."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EMBEDDED = ROOT / "crates" / "rocket-catalog" / "data"
SPLIT = ROOT / "data"
COUNT_FILES = ["README.md", "docs/FAQ.md", "docs/USER_GUIDE.md", "ui/index.html"]
COUNT_PATTERNS = {"vehicles": r"\b(\d+) launch vehicles\b", "engines": r"\b(\d+) (?:rocket )?engines\b"}
README_METRIC_KEYS: list[str] = ["structural_mdape_pct", "cost_mdape_pct"]
Record = dict[str, object]


def read(rel: str) -> str:
    """Read UTF-8 text normalized to LF line endings."""
    return (ROOT / rel).read_text(encoding="utf-8").replace("\r\n", "\n")


def load_embedded(kind: str) -> dict[str, Record]:
    """Load embedded catalog records keyed by id value."""
    return {rec["id"]["value"]: rec for rec in json.loads(read(f"crates/rocket-catalog/data/{kind}.json"))}


def check_split(kind: str, embedded: dict[str, Record], write: bool) -> list[str]:
    """Verify split JSON files match embedded catalog records."""
    errors: list[str] = []
    for rec_id, rec in embedded.items():
        path = SPLIT / kind / f"{rec_id}.json"
        if not path.exists():
            if write:
                path.write_text(json.dumps(rec, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
            else:
                errors.append(f"missing split file data/{kind}/{rec_id}.json")
        elif json.loads(path.read_text(encoding="utf-8")) != rec:
            if write:
                path.write_text(json.dumps(rec, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
            else:
                errors.append(f"data/{kind}/{rec_id}.json differs from the embedded record")
    for path in (SPLIT / kind).glob("*.json"):
        if path.stem not in embedded:
            errors.append(f"data/{kind}/{path.name} has no embedded record")
    return errors


def check_provenance(kind: str, embedded: dict[str, Record]) -> list[str]:
    """Verify primary_source fields are listed in verified_fields.json."""
    verified = json.loads(read("data/citations/verified_fields.json"))[kind]
    errors: list[str] = []
    for rec_id, rec in embedded.items():
        for name, field in rec.items():
            if isinstance(field, dict) and field.get("status") == "primary_source" and name not in verified.get(rec_id, []):
                errors.append(f"{kind}/{rec_id}.{name} is primary_source but is not in data/citations/verified_fields.json")
    return errors


def check_counts(counts: dict[str, int]) -> list[str]:
    """Verify published vehicle and engine counts match catalog totals."""
    errors: list[str] = []
    for rel in COUNT_FILES:
        text = read(rel)
        for kind, pattern in COUNT_PATTERNS.items():
            for match in re.finditer(pattern, text):
                if int(match.group(1)) != counts[kind]:
                    errors.append(f"{rel}: '{match.group(0)}' but the catalog has {counts[kind]} {kind}")
    for kind, pattern in COUNT_PATTERNS.items():
        if not re.search(pattern, read("README.md")):
            errors.append(f"README.md states no {kind} count")
    return errors


def check_validation() -> list[str]:
    """Verify published validation metrics match docs/validation_metrics.json."""
    metrics_path = ROOT / "docs" / "validation_metrics.json"
    if not metrics_path.exists():
        return ["docs/validation_metrics.json is missing"]
    metrics_text = read("docs/validation_metrics.json").strip()
    errors: list[str] = []
    if metrics_text not in read("docs/MODEL_VALIDATION.md"):
        errors.append("docs/MODEL_VALIDATION.md does not contain the current docs/validation_metrics.json block")
    metrics = json.loads(metrics_text)
    for key in README_METRIC_KEYS:
        if f"{round(metrics[key])}%" not in read("README.md"):
            errors.append(f"README.md does not state {key} = {round(metrics[key])}%")
    return errors


def main() -> int:
    """Run all catalog and documentation claim checks."""
    write = "--write-split" in sys.argv[1:]
    errors: list[str] = []
    counts: dict[str, int] = {}
    for kind in ("vehicles", "engines"):
        embedded = load_embedded(kind)
        counts[kind] = len(embedded)
        errors += check_split(kind, embedded, write)
        errors += check_provenance(kind, embedded)
    errors += check_counts(counts)
    errors += check_validation()
    print(f"vehicles={counts['vehicles']} engines={counts['engines']}")
    for err in errors[:20]:
        print(f"ERROR {err}")
    if len(errors) > 20:
        print(f"... {len(errors) - 20} more")
    print("Claims check passed." if not errors else f"Claims check failed: {len(errors)} error(s).")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())

"""Refresh saved CSVs and the marked benchmark tables after a completed run."""
from pathlib import Path
import sys

from tables import tables


SECTIONS = {
    "README.md": {"quality": "Layout quality", "performance": "Performance"},
    "docs/benchmarks.md": {
        "quality-by-input": "Quality by input",
        "independent-routes": "Independent routes",
        "automatic-bundling": "Automatic bundling",
    },
}


def update(directory, root):
    rendered = tables(directory)
    pending = {}
    # Prepare every replacement before writing any saved result.
    for name, sections in SECTIONS.items():
        path = root / name
        document = path.read_text(encoding="utf-8")
        for marker, title in sections.items():
            begin = f"<!-- BEGIN benchmark: {marker} -->"
            end = f"<!-- END benchmark: {marker} -->"
            first = document.index(begin) + len(begin)
            last = document.index(end, first)
            document = document[:first] + f"\n\n{rendered[title]}\n\n" + document[last:]
        pending[path] = document.encode("utf-8")
    for name in ("quality.csv", "timing.csv"):
        pending[root / "benchmarks/baselines" / name] = (directory / name).read_bytes()
    for path, content in pending.items():
        path.write_bytes(content)


if __name__ == "__main__":
    update(Path(sys.argv[1]), Path(__file__).resolve().parents[2])
    print("Updated benchmarks/baselines, README.md and docs/benchmarks.md")

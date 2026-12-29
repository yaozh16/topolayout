"""Render the README and per-case benchmark tables from one set of measurements."""
import csv
from decimal import Decimal
from pathlib import Path
import sys

ENGINES = {"topolayout": "topolayout", "pele": "Pele", "shoal": "Shoal"}
METRICS = {
    "node_overlaps": ("Overlapping node pairs", "Node overlaps"),
    "through_nodes": ("Edges through unrelated nodes", "Hits"),
    "crossings": ("Edge crossings", "Crossings"),
    "marked_crossings": ("Crossings marked by line jumps", "Marked"),
    "overlap_length": ("Overlapping edge length", "Overlap"),
    "bends": ("Bends", "Bends"),
    "length": ("Total edge length", "Length"),
    "area": ("Layout area", "Area"),
}
GRAPHS = {
    "tree": "Binary tree", "sparse": "Random tree", "fan": "Branching DAG",
    "cycle": "Cyclic graph", "socket_fanout": "Channel fan-out",
    "socket_fanin": "Channel fan-in", "socket_mixed": "Mixed channels",
}


def rows(path):
    cases = {}
    with path.open() as stream:
        for row in csv.DictReader(stream):
            cases.setdefault(row["case"], {})[row["engine"]] = row
    return cases


def table(headers, data, labels=1):
    def line(values):
        return "| " + " | ".join(values) + " |"
    rule = "|" + "---|" * labels + "---:|" * (len(headers) - labels)
    return "\n".join([line(headers), rule, *map(line, data)])


def quality(cases):
    # An unsupported input is omitted for every engine in the totals only.
    shared = [case for case in cases.values()
              if all(case[e]["crossings"] != "N/A" for e in ENGINES)]
    totals = []
    for field, (label, _) in METRICS.items():
        sums = [sum(Decimal(case[e][field]) for case in shared) for e in ENGINES]
        totals.append([label, *(f"{v:,.0f}" for v in sums)])
    summary = table(["Metric", *ENGINES.values()], totals)

    details = []
    for case in cases.values():
        for engine, name in ENGINES.items():
            row = case[engine]
            values = [row[k] for k in METRICS]
            details.append([row["input"], name, *values])
    return summary, table(["Input", "Engine", *(v[1] for v in METRICS.values())], details, 2)


def runtime(cases, mode, brief=False):
    data = []
    for key, case in cases.items():
        kind, size, routing = key.split("-")
        if routing != mode:
            continue
        if brief and (kind not in ("tree", "cycle", "fan") or size not in ("100", "1000")):
            continue
        # The channel generator adds two endpoints to the requested channel count.
        nodes = int(size) + (2 if kind.startswith("socket_") else 0)
        edges = int(case["topolayout"]["edges"])
        times = [case[e]["p50_us"] for e in ENGINES]
        data.append([GRAPHS[kind], f"{nodes:,}", f"{edges:,}",
                     *("N/A" if t == "N/A" else f"{Decimal(t)/1000:.3f}" for t in times)])
    data.sort(key=lambda row: (row[0], int(row[1].replace(",", ""))))
    return table(["Graph", "Nodes", "Edges", *(name + " (ms)" for name in ENGINES.values())], data)


def tables(directory):
    summary, details = quality(rows(directory / "quality.csv"))
    timing = rows(directory / "timing.csv")
    return {
        "Layout quality": summary,
        "Performance": runtime(timing, "off", brief=True),
        "Quality by input": details,
        "Independent routes": runtime(timing, "off"),
        "Automatic bundling": runtime(timing, "auto"),
    }


if __name__ == "__main__":
    for title, body in tables(Path(sys.argv[1])).items():
        print(f"## {title}\n\n{body}\n")

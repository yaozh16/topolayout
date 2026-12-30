"""Large functional cases, independent of timed comparisons with other engines."""
import csv
from pathlib import Path
import sys

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from progress import log
from cases import aggregate, membership, resources, machine
from report import compute


def main(work):
    rows = [["case","nodes","edges","visible_nodes","visible_edges","mapped_edges"]]
    inputs = [("compound",machine(976)),("shared",resources(500)),
              ("metrics",resources(256,True)),("membership",membership(256)),
              ("aggregation",aggregate(998))]
    for index,(label,doc) in enumerate(inputs,1):
        log(f"[stress {index}/{len(inputs)}] {label} | "
            f"{len(doc['nodes'])} nodes, {len(doc['edges'])} edges")
        doc.setdefault("view",{})
        g=compute(work,doc)
        m=g["view"]["origins"]
        for name in ("nodes","edges"):
            ids=[i for bucket in m[name] for i in bucket]
            if name=="edges":
                ids.extend(i for bucket in m["internal_edges"] for i in bucket)
            if sorted(ids)!=list(range(len(doc[name]))):
                raise ValueError(f"incomplete {name} in {label}")
        if any(x!=u and y!=v for e in g["edges"]
               for (x,y),(u,v) in zip(e["points"],e["points"][1:])):
            raise ValueError(f"diagonal path in {label}")
        rows.append([label,len(doc["nodes"]),len(doc["edges"]),len(g["nodes"]),
                     len(g["edges"]),len(m["edge_map"])])
        log(f"[stress {index}/{len(inputs)}] {label} | completed")
    csv.writer(sys.stdout,lineterminator="\n").writerows(rows)


if __name__=="__main__":
    main(Path(sys.argv[1]).resolve())

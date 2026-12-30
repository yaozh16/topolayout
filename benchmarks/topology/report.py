"""Compare identical synthetic inputs and measure physical and per-edge geometry."""
import argparse
from collections import defaultdict
import csv
import json
import os
from pathlib import Path
import subprocess
import sys

from cases import aggregate, machine, membership, pipeline, resources, sockets

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/"benchmarks"))
from progress import log


def compute(exe, doc):
    cmd = ["prlimit", "--cpu=60", "--as=536870912", "--core=0", "--", exe, "layout"]
    raw = subprocess.check_output(cmd, input=json.dumps(doc).encode(), timeout=90)
    return json.loads(raw)


def metrics(g, auto):
    # Split collinear runs by axis and fixed coordinate. A shared prefix or
    # suffix needs the same terminal, preceding bends and direction of travel.
    axes = [defaultdict(list), defaultdict(list)]
    bends = length = straight = 0
    for i,e in enumerate(g["edges"]):
        pts = [tuple(round(v,6) for v in p) for p in e["points"]]
        bends += len(pts)-2
        straight += len(pts)==2
        for j,(p,q) in enumerate(zip(pts,pts[1:])):
            k = int(p[0]==q[0])
            assert p[1-k]==q[1-k]
            l,h = sorted([p[k],q[k]])
            if h==l:
                continue
            length += h-l
            start = e["source"], tuple(pts[:j+1]), p[k]<q[k]
            end = e["target"], tuple(pts[j+1:]), p[k]<q[k]
            axes[k][p[1-k]].append((l,h,i,start,end))
    raw = shared = unwanted = 0
    visible = set()
    for y,hs in axes[0].items():
        for x,vs in axes[1].items():
            hor = [i for l,h,i,*_ in hs if l<x<h]
            if not hor:
                continue
            for t,b,j,*_ in vs:
                if t<y<b:
                    hits = len(hor)-(j in hor)
                    raw += hits
                    if hits:
                        visible.add((x,y))
    for lines in axes:
        for row in lines.values():
            for idx,(l,h,i,start,end) in enumerate(row):
                for a,b,j,s,t in row[:idx]:
                    if i==j:
                        continue
                    common = max(0,min(h,b)-max(l,a))
                    if auto and (start==s or end==t):
                        shared += common
                    else:
                        unwanted += common
    ns = g["nodes"]
    aligned = sum(any(abs(n["x"]-m["x"])<1e-6 or abs(n["y"]-m["y"])<1e-6
                      for m in ns if m!=n) for n in ns)
    # Ignore zero-area contacts on node boundaries, including floating roundoff.
    hits = sum(1 for k,lines in enumerate(axes) for fixed,row in lines.items()
               for n in ns if n["yx"[k]]+1e-6<fixed<n["yx"[k]]+n[("height","width")[k]]-1e-6
               for lo,hi,i,_,_ in row if n["id"] not in (g["edges"][i]["source"],g["edges"][i]["target"])
               and hi>n["xy"[k]]+1e-6 and lo<n["xy"[k]]+n[("width","height")[k]]-1e-6)
    collisions = sum(all(max(a[k],b[k])+1e-6 < min(a[k]+a[s],b[k]+b[s])
                         for k,s in [("x","width"),("y","height")])
                     for idx,a in enumerate(ns) for b in ns[:idx])
    return dict(nodes=len(ns),edges=len(g["edges"]),width=round(g["width"],2),
                through_nodes=hits,node_overlaps=collisions,
                height=round(g["height"],2),crossings=raw,visible_crossings=len(visible),
                shared_length=round(shared,2),unintended_overlap=round(unwanted,2),
                bends=bends,length=round(length,2),straight=straight,aligned_nodes=aligned)


def cases():
    yield "pipeline", pipeline()
    yield "aggregation-100", aggregate(98)
    for count in (42,43,44,45,64,98,128):
        yield f"socket_fanout-{count}", sockets(count)
    yield "socket_fanin-44", sockets(44,True)
    yield "numa_membership-32", membership(32)
    yield "shared_memory-32", resources(32)
    yield "hardware_metrics-16", resources(16,True)
    for n in (16,44,128):
        yield f"compound_system-{n+24}", machine(n)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--baseline",type=Path)
    p.add_argument("--out",type=Path,default=ROOT/"target/benchmarks")
    p.add_argument("--exe",type=Path,default=ROOT/"target/release/topolayout")
    p.add_argument("--drawings",type=Path)
    opts = p.parse_args()
    os.sched_setaffinity(0,{int(os.getenv("BENCH_CPU",max(os.sched_getaffinity(0))))})
    rows, drawings = [], {}
    inputs = list(cases())
    for index,(name,doc) in enumerate(inputs,1):
        drawings[name] = {}
        for mode in ("baseline","off","auto"):
            if mode=="baseline" and (not opts.baseline or "view" in doc):
                continue
            log(f"[topology {index}/{len(inputs)}] {name} | {mode}")
            current = mode!="baseline"
            req = dict(doc,options={"bundling":mode}) if current else doc
            g = compute(opts.exe if current else opts.baseline,req)
            row = dict(case=name,mode=mode,**metrics(g,mode=="auto"))
            if current and (row["through_nodes"] or row["node_overlaps"]):
                raise ValueError(f"invalid geometry in {name} {mode}")
            rows.append(row)
            drawings[name][mode] = dict(geometry=g,metrics=row)
        log(f"[topology {index}/{len(inputs)}] {name} | completed")
    fan = {r["case"]:r["crossings"] for r in rows if r["mode"]=="auto"}
    if fan["socket_fanout-44"]>min(1260,fan["socket_fanout-43"]+420):
        raise ValueError("fan crossing regression")
    by_mode = {r["mode"]:r for r in rows if r["case"]=="compound_system-68"}
    if opts.baseline and by_mode["auto"]["unintended_overlap"]>by_mode["baseline"]["unintended_overlap"]/2:
        raise ValueError("compound overlap regression")
    opts.out.mkdir(parents=True,exist_ok=True)
    with (opts.out/"topology.csv").open("w") as stream:
        writer=csv.DictWriter(stream,fieldnames=rows[0].keys(),lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    if opts.drawings:
        opts.drawings.write_text(json.dumps(drawings))

if __name__=="__main__":
    main()

"""Run pinned single-case workers. A missing or failed case invalidates the run."""
import csv
import json
import math
import os
from pathlib import Path
import platform
import statistics
import subprocess
import sys
import time


def invoke(*cmd, data=None):
    proc = subprocess.run(
        ["prlimit", "--as=536870912", "--cpu=60", "--core=0", "--", *cmd],
        check=True, timeout=90, input=data, stdout=subprocess.PIPE)
    return proc.stdout


def sample_lines(*args):
    return [list(map(int, line.split())) for line in invoke(*args).splitlines()]


def stats(values):
    if len(values) != 42 or min(values) <= 0:
        raise ValueError("incomplete timing series")
    return (statistics.median(values)/1000,
            sorted(values)[math.ceil(.95*len(values))-1]/1000)


def workloads():
    for size in ("10","30","50","100","200","500","1000"):
        for kind in ("tree","sparse","fan","cycle"):
            yield kind,size,"off"
    for kind in ("socket_fanout","socket_fanin","socket_mixed"):
        for size in ("44","128","512"):
            for mode in ("off","auto"):
                yield kind,size,mode


def cases(work, reports):
    engines = ("topolayout", "shoal")
    timings = ["case,engine,edges,build_us,p50_us,p95_us,layouts_per_second_at_p50,"
               "copy_us,allocations,bytes,peak_heap_delta"]
    with (reports/"samples.csv").open("w") as stream:
        raw = csv.writer(stream, lineterminator="\n")
        raw.writerow(["case", "engine", "block", "sample", "build_ns", "layout_ns", "copy_ns"])
        for kind,size,mode in workloads():
            label = f"{kind}-{size}-{mode}"
            values = {e: [[],[],[]] for e in engines}
            edges = None
            # Use fresh processes, reversing the engine order for the second block.
            for block, order in enumerate((engines, engines[::-1])):
                for engine in order:
                    count, *rows = sample_lines(work/"worker", engine, kind, size, mode)
                    if edges is None:
                        edges = count
                    if count != edges or len(rows)!=3 or any(len(r)!=21 for r in rows):
                        raise ValueError(f"invalid samples for {label} {engine}")
                    for i,row in enumerate(zip(*rows)):
                        raw.writerow([label,engine,block,i,*row])
                    for dst,src in zip(values[engine],rows):
                        dst.extend(src)
            for engine in engines:
                count, (alloc,total,peak) = sample_lines(work/"memory",engine,kind,size,mode)
                if count!=edges or not 0 < peak <= total:
                    raise ValueError(f"invalid allocation counters for {label} {engine}")
                build,layout,copy=values[engine]
                p50,p95=stats(layout)
                timings.append(f"{label},{engine},{edges[0]},{stats(build)[0]:.2f},"
                               f"{p50:.2f},{p95:.2f},{1e6/p50:.1f},{stats(copy)[0]:.2f},"
                               f"{alloc},{total},{peak}")
    (reports/"timing.csv").write_text("\n".join(timings)+"\n")


def crossings(work, reports):
    # The same graph and renderer-independent polylines in every process.
    modes = ["none", "arc", "gap"]
    values = {name: [] for name in modes}
    with (reports/"crossing_samples.csv").open("w") as f:
        raw = csv.writer(f, lineterminator="\n")
        raw.writerow(["case", "mode", "block", "sample", "layout_ns"])
        for block, order in enumerate((modes, modes[::-1])):
            for mode in order:
                samples, = sample_lines(work/"worker", "crossings", mode)
                if len(samples) != 21:
                    raise ValueError("incomplete crossing measurements")
                values[mode].extend(samples)
                raw.writerows(("T16_dense", mode, block, i, v) for i,v in enumerate(samples))
    with (reports/"crossing_timing.csv").open("w") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(["case", "mode", "p50_us", "p95_us"])
        for mode, samples in values.items():
            out.writerow(["T16_dense", mode, *stats(samples)])


def cli_samples(exe):
    # Time process startup and both pipes. Resource limits are already inherited.
    data=sys.stdin.buffer.read()
    expected=None
    for i in range(-3,21):
        start=time.perf_counter_ns()
        result=subprocess.run([exe,"layout"],input=data,stdout=subprocess.PIPE,check=True)
        elapsed=time.perf_counter_ns()-start
        if expected is None:
            expected=result.stdout
        if result.stdout!=expected:
            raise ValueError("CLI results differ")
        if i>=0:
            print(elapsed)


def calls(work, reports, cli):
    data=Path("../examples/input-json/17-numa.json").read_bytes()
    reference=work/"reference"
    reference.write_bytes(invoke(cli,"layout",data=data))
    jobs={
        "static": [work/"static",reference,"static"],
        "dynamic": [work/"dynamic",reference,"dynamic"],
        "reload": [work/"dynamic",reference,"reload"],
        "cli": [sys.executable,__file__,"--cli",cli],
        "forest_full": [work/"worker","session","full"],
        "forest_cached": [work/"worker","session","cached"],
    }
    values={name:[] for name in jobs}
    for order in (list(jobs),list(reversed(jobs))):
        for name in order:
            values[name].extend(map(int,invoke(*jobs[name],data=data).split()))
    rows=["mode,p50_us,p95_us"]
    for name,series in values.items():
        p50,p95=stats(series)
        rows.append(f"{name},{p50:.2f},{p95:.2f}")
    (reports/"integration.csv").write_text("\n".join(rows)+"\n")


if __name__=="__main__":
    if sys.argv[1]=="--cli":
        cli_samples(sys.argv[2])
    else:
        work=Path(sys.argv[1])
        out=work/"reports"
        cpus=list(os.sched_getaffinity(0))
        if len(cpus)!=1:
            raise SystemExit("Use run.sh to pin all workers first")
        cargo_metadata=json.loads(subprocess.check_output(
            ["cargo","+stable","metadata","--format-version","1","--locked","--offline"],text=True))
        versions={p["name"]:p["version"] for p in cargo_metadata["packages"]}
        metadata=dict(machine=platform.machine(), platform=platform.system(),
                      topolayout=versions["topolayout"],shoal=versions["merman-layout-shoal"],
                      rustc=subprocess.check_output(["rustc","+stable","-V"],text=True).strip(),
                      cpu=cpus[0], workers=1, address_space_mib=512, cpu_seconds=60,
                      wall_seconds=90, seed=42, warmups_per_block=3,
                      samples_per_block=21, order=["topolayout","shoal","shoal","topolayout"])
        (out/"environment.json").write_text(json.dumps(metadata,indent=2)+"\n")
        cases(work,out)
        crossings(work,out)
        calls(work,out,sys.argv[2])

"""Run pinned single-case workers. A missing or failed case invalidates the run."""
import csv
import json
import math
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

from progress import log


# V8 reserves virtual address space for its code and the TypeScript loader.
ADDRESS_SPACE_MIB = 1024
MIN_WARMUPS = 50
WARMUP_ELEMENTS = 100_000
SAMPLES = 21
ENGINES = ("topolayout", "pele", "shoal")


def invoke(*cmd, data=None):
    proc = subprocess.run(
        ["prlimit", f"--as={ADDRESS_SPACE_MIB << 20}", "--cpu=60", "--core=0", "--", *cmd],
        check=True, timeout=90, input=data, stdout=subprocess.PIPE)
    return proc.stdout


def sample_lines(*args):
    return [list(map(int, line.split())) for line in invoke(*args).splitlines()]


def stats(values):
    if len(values) != 2 * SAMPLES or min(values) <= 0:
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


def measure_block(work, engine, args, source, graph, warmups):
    # Only the native workers provide construction and copy timings.
    if engine == "pele":
        output = invoke("node", "--disable-wasm-trap-handler", "--v8-pool-size=1",
                        "--disable-warning=ExperimentalWarning", "--experimental-transform-types",
                        "comparisons/time-pele.mjs", source, str(warmups), str(SAMPLES), data=graph)
        count, times = output.splitlines()
        return [int(count)], [[], list(map(int, times.split())), []]
    count, *rows = sample_lines(work/"worker", engine, *args, str(warmups))
    return count, rows


def cases(work, reports, source):
    jobs = list(workloads())
    header = ["case", "engine", "edges", "build_us", "p50_us", "p95_us",
              "layouts_per_second_at_p50", "copy_us", "allocations", "bytes", "peak_heap_delta"]
    with (reports/"samples.csv").open("w") as stream, (reports/"timing.csv").open("w") as summary:
        raw = csv.writer(stream, lineterminator="\n")
        raw.writerow(["case", "engine", "block", "sample", "build_ns", "layout_ns", "copy_ns"])
        timings = csv.writer(summary, lineterminator="\n")
        timings.writerow(header)
        for index, args in enumerate(jobs, 1):
            kind, size, mode = args
            label = "-".join(args)
            prefix = f"[timing {index}/{len(jobs)}] {label}"
            # Pele has no matching bus routing mode.
            engines = ENGINES if mode == "off" else ("topolayout", "shoal")
            graph = invoke(work/"worker", "input", kind, size)
            inputs = json.loads(graph)
            edges = len(inputs["pairs"])
            # Small inputs need more iterations to warm up the JavaScript JIT.
            # Use the same number of calls in all workers for this graph.
            warmups = max(MIN_WARMUPS, math.ceil(WARMUP_ELEMENTS / (len(inputs["sizes"]) + edges)))
            values = {e: [[], [], []] for e in engines}
            # Use fresh processes, reversing the engine order for the second block.
            for block, order in enumerate((engines, engines[::-1])):
                for engine in order:
                    log(f"{prefix} | {engine} | round {block + 1}/2 | "
                        f"warmup {warmups} + samples {SAMPLES}")
                    count, rows = measure_block(work, engine, args, source, graph, warmups)
                    expected = [0, SAMPLES, 0] if engine == "pele" else [SAMPLES] * 3
                    if count != [edges] or list(map(len, rows)) != expected:
                        raise ValueError(f"invalid samples for {label} {engine}")
                    for i in range(SAMPLES):
                        raw.writerow([label, engine, block, i, *(r[i] if r else "" for r in rows)])
                    for dst, src in zip(values[engine], rows):
                        dst.extend(src)
            for engine in ENGINES:
                if engine not in engines:
                    timings.writerow([label, engine, edges] + ["N/A"] * (len(header) - 3))
                    continue
                build, layout, copy = values[engine]
                p50, p95 = stats(layout)
                build_us = copy_us = alloc = total = peak = ""
                if engine != "pele":
                    log(f"{prefix} | {engine} | memory")
                    count, (alloc, total, peak) = sample_lines(work/"memory", engine, *args)
                    if count != [edges] or not 0 < peak <= total:
                        raise ValueError(f"invalid allocation counters for {label} {engine}")
                    build_us = f"{stats(build)[0]:.2f}"
                    copy_us = f"{stats(copy)[0]:.2f}"
                timings.writerow([label, engine, edges, build_us, f"{p50:.2f}", f"{p95:.2f}",
                                  f"{1e6/p50:.1f}", copy_us, alloc, total, peak])
            summary.flush()
            log(f"{prefix} | completed")


def crossings(work, reports):
    # The same graph and renderer-independent polylines in every process.
    modes = ["none", "arc", "gap"]
    values = {name: [] for name in modes}
    with (reports/"crossing_samples.csv").open("w") as f:
        raw = csv.writer(f, lineterminator="\n")
        raw.writerow(["case", "mode", "block", "sample", "layout_ns"])
        for block, order in enumerate((modes, modes[::-1])):
            for index, mode in enumerate(order, 1):
                log(f"[crossings {block * len(modes) + index}/{2 * len(modes)}] "
                    f"{mode} | round {block + 1}/2")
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
    for block,order in enumerate((list(jobs),list(reversed(jobs)))):
        for index,name in enumerate(order,1):
            log(f"[integration {block * len(jobs) + index}/{2 * len(jobs)}] "
                f"{name} | round {block + 1}/2")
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
        source = Path(sys.argv[3])
        cases(work,out,source)
        crossings(work,out)
        calls(work,out,sys.argv[2])

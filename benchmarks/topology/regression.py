"""Paired SDK measurements for the previous and current implementation."""
import csv
from pathlib import Path
import sys

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from benchmark import sample_lines, stats  # noqa: E402
from progress import log


def main(work):
    programs = {"base":work/"baseline-worker",
                "current":work/"worker"}
    sizes = (100,500,1000)
    kinds = ("tree","sparse","fan","cycle")
    summary = [["case","build","p50_us","p95_us"]]
    with (work/"reports/regression_samples.csv").open("w") as f:
        raw = csv.writer(f,lineterminator="\n")
        raw.writerow(["case","build","block","sample","layout_ns"])
        for size_index,n in enumerate(sizes):
            for kind_index,kind in enumerate(kinds,1):
                case = f"{kind}-{n}"
                index = size_index * len(kinds) + kind_index
                prefix = f"[regression {index}/{len(sizes) * len(kinds)}] {case}"
                times = {k:[] for k in programs}
                counts = set()
                for block,order in enumerate([list(programs),list(reversed(programs))]):
                    for name in order:
                        log(f"{prefix} | {name} | round {block + 1}/2")
                        count,_,layout,_ = sample_lines(programs[name],"topolayout",kind,str(n),"auto")
                        counts.add(tuple(count))
                        if len(layout)!=21:
                            raise ValueError("incomplete block")
                        times[name].extend(layout)
                        raw.writerows((case,name,block,i,t) for i,t in enumerate(layout))
                if len(counts)!=1:
                    raise ValueError("different edge counts")
                for name,values in times.items():
                    summary.append([case,name,*stats(values)])
                log(f"{prefix} | completed")
    with (work/"reports/regression.csv").open("w") as f:
        csv.writer(f,lineterminator="\n").writerows(summary)


if __name__=="__main__":
    main(Path(sys.argv[1]))

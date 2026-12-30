# Shared Linux benchmark policy. Only children of the runner inherit affinity.
mkdir -p ../target
exec 9>../target/bench.lock
flock -n 9 || { echo "Another benchmark is running" >&2; exit 1; }
cpu=${BENCH_CPU:-$(python3 -c 'import os;print(max(os.sched_getaffinity(0)))')}
python3 - "$cpu" <<'PY'
import sys,os
if int(sys.argv[1]) not in os.sched_getaffinity(0):
    raise SystemExit("Select one CPU in the allowed set")
PY
LC_ALL=C taskset -pc "$cpu" $$ >&2
export CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
unset CARGO_TARGET_DIR

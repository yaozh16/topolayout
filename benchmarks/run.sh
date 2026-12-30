#!/usr/bin/env bash
# Run isolated comparisons and refresh the saved measurements and documentation.
# Parse the entire run before starting, so edits cannot move the next command.
{
set -euo pipefail
update=true
ref=
for arg in "$@"; do
    case "$arg" in
        --no-update) update=false ;;
        -h|--help)
            echo "Usage: bash benchmarks/run.sh [--no-update] [PELE_SOURCE]"
            exit 0
            ;;
        *) ref="$(realpath "$arg")" ;;
    esac
done
export TOPOLAYOUT_BENCH_START=$(date +%s)
progress() {
    local elapsed=$(( $(date +%s) - TOPOLAYOUT_BENCH_START ))
    printf '[%02d:%02d] %s\n' "$((elapsed / 60))" "$((elapsed % 60))" "$*" >&2
}
bench_stage=0
bench_stages=7
if [[ -n "${BASELINE_REV:-}" ]]; then bench_stages=$((bench_stages + 2)); fi
stage() {
    bench_stage=$((bench_stage + 1))
    progress "[stage $bench_stage/$bench_stages] $*"
}
stage "Preparing the benchmark environment and Pele source"
cd "$(dirname "$0")"
source limits.sh
if [[ -z "$ref" ]]; then
    ref="$(pwd)/../local/pele"
    if [[ ! -d "$ref" ]]; then
        mkdir -p ../local
        git clone --depth 1 --branch 1.13.0 https://github.com/obsidianmd/pele.git "$ref"
    fi
fi
work="$(pwd)/../target/benchmark-work"
rm -rf "$work"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/reports"
baseline=()
if [[ -n "${BASELINE_REV:-}" ]]; then
    stage "Building the baseline revision"
    # Commits before the directory migration store their worker in tools/evaluation.
    mkdir -p "$work/base"
    git -C .. archive "$BASELINE_REV" | tar -x -C "$work/base"
    worker="$work/base/benchmarks"
    if [[ ! -d "$worker" ]]; then worker="$work/base/tools/evaluation"; fi
    cargo +stable build --locked --release --manifest-path "$worker/Cargo.toml"
    cp "$worker/target/release/evaluation" "$work/baseline-worker"
    # Before 0.2 the CLI was a separate workspace package.
    cli=(-p topolayout --features cli)
    if [[ -f "$work/base/crates/topolayout-cli/Cargo.toml" ]]; then cli=(-p topolayout-cli); fi
    cargo +stable build --locked --release --manifest-path "$work/base/Cargo.toml" "${cli[@]}"
    baseline=(--baseline "$work/base/target/release/topolayout")
fi
stage "Building benchmark workers, CLI and C callers"
cargo +stable build --locked --release --bin evaluation
cp target/release/evaluation "$work/worker"
cargo +stable build --locked --release --bin evaluation --features memory
cp target/release/evaluation "$work/memory"
cargo +stable build --manifest-path ../Cargo.toml --locked --release -p topolayout --features cli
cargo +stable build --manifest-path ../Cargo.toml --locked --release -p topolayout-ffi
bin="$(realpath ../target/release)"
export TOPOLAYOUT_LIB="$bin/libtopolayout_ffi.so"
cc_args=(-std=c11 -Wall -Wextra -Werror -O2 -I../crates/topolayout-ffi/include calls.c)
cc "${cc_args[@]}" "$bin/libtopolayout_ffi.a" -ldl -lpthread -lm -o "$work/static"
cc "${cc_args[@]}" -DDYNAMIC -ldl -o "$work/dynamic"
stage "Measuring layout, line jumps and integration calls"
python3 benchmark.py "$work" "$bin/topolayout" "$ref"
stage "Building and measuring the quality comparison"
cargo +stable build --locked --release --bin layout-example --features shoal-groups
node --experimental-transform-types comparisons/quality.mjs "$ref" target/release/layout-example "$work/reports"
if (( ${#baseline[@]} )); then
    stage "Comparing execution times with the baseline revision"
    python3 -B topology/regression.py "$work"
fi
stage "Running large graph stress cases"
python3 -B topology/stress.py "$bin/topolayout" > "$work/reports/stress.csv"
stage "Checking synthetic network geometry"
python3 -B topology/report.py "${baseline[@]}" --out "$work/reports"
stage "Saving results"
out=$(mktemp -d ../target/benchmarks.XXXXXXXX)
cp -r "$work/reports/." "$out/"
echo "Benchmark results in $(realpath "$out")"
if [[ "$update" == true ]]; then
    progress "Updating saved CSVs and documentation tables"
    python3 -B comparisons/update.py "$out"
fi
progress "Completed"
exit 0
}

#!/usr/bin/env bash
# Build isolated workers and publish completed results outside the documentation tree.
set -euo pipefail
ref="$(realpath "${1:?expected Pele 1.13.0 source directory}")"
cd "$(dirname "$0")"
source limits.sh
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/reports"
baseline=()
if [[ -n "${BASELINE_REV:-}" ]]; then
    # Commits before the directory migration store their worker in tools/evaluation.
    mkdir -p "$work/base"
    git -C .. archive "$BASELINE_REV" | tar -x -C "$work/base"
    worker="$work/base/benchmarks"
    if [[ ! -d "$worker" ]]; then worker="$work/base/tools/evaluation"; fi
    cargo +stable build --locked --release --manifest-path "$worker/Cargo.toml"
    cp "$worker/target/release/evaluation" "$work/baseline-worker"
    cargo +stable build --locked --release --manifest-path "$work/base/Cargo.toml" -p topolayout-cli
    baseline=(--baseline "$work/base/target/release/topolayout")
fi
cargo +stable build --locked --release --bin evaluation
cp target/release/evaluation "$work/worker"
cargo +stable build --locked --release --bin evaluation --features memory
cp target/release/evaluation "$work/memory"
cargo +stable build --manifest-path ../Cargo.toml --locked --release -p topolayout-ffi -p topolayout-cli
bin="$(realpath ../target/release)"
export TOPOLAYOUT_LIB="$bin/libtopolayout_ffi.so"
cc_args=(-std=c11 -Wall -Wextra -Werror -O2 -I../crates/topolayout-ffi/include calls.c)
cc "${cc_args[@]}" "$bin/libtopolayout_ffi.a" -ldl -lpthread -lm -o "$work/static"
cc "${cc_args[@]}" -DDYNAMIC -ldl -o "$work/dynamic"
node --experimental-transform-types comparisons/pele.mjs "$ref" "$bin/topolayout" "$work/reports"
python3 benchmark.py "$work" "$bin/topolayout"
if (( ${#baseline[@]} )); then
    python3 -B topology/regression.py "$work"
fi
python3 -B topology/stress.py "$bin/topolayout" > "$work/reports/stress.csv"
python3 -B topology/report.py "${baseline[@]}" --out "$work/reports"
out=$(mktemp -d ../target/benchmarks.XXXXXXXX)
cp -r "$work/reports/." "$out/"
echo "Benchmark results in $(realpath "$out")"

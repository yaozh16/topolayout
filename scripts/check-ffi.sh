#!/usr/bin/env bash
# Compare static and dynamically loaded C callers with the CLI on Linux.
set -euo pipefail
cd "$(dirname "$0")/.."
# Separate builds keep PNG and CLI dependencies out of the native libraries.
cargo build --release --locked -p topolayout --features cli --bin topolayout
cargo build --release --locked -p topolayout-ffi
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
bin="${CARGO_TARGET_DIR:-target}/release"
base=crates/topolayout-ffi
export TOPOLAYOUT_LIB="$(realpath "$bin/libtopolayout_ffi.so")"
cc_args=(-std=c11 -Wall -Wextra -Werror -I"$base/include" "$base/examples/consumer.c")
cc "${cc_args[@]}" "$bin/libtopolayout_ffi.a" -ldl -lpthread -lm -o "$work/static"
cc "${cc_args[@]}" -DDYNAMIC -ldl -o "$work/dynamic"
for fixture in examples/input-json/*.json; do
    "$bin/topolayout" layout "$fixture" > "$work/reference"
    for kind in static dynamic; do
        "$work/$kind" <"$fixture" >"$work/$kind.json"
        cmp "$work/reference" "$work/$kind.json"
        echo "$kind matched $fixture"
    done
done

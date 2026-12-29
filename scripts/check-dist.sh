#!/usr/bin/env bash
# Install the CLI and FFI from local release archives and compare their layouts.
set -euo pipefail
cd "$(dirname "$0")/.."
dist_dir="$PWD/target/distrib"
host=$(rustc -vV | sed -n 's/^host: //p')
archive="topolayout-ffi-$host"
fixture=examples/input-json/01-services.json
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir "$work/home"
env -i PATH="$PATH" HOME="$work/home" \
    TOPOLAYOUT_DOWNLOAD_URL="file://$dist_dir" \
    TOPOLAYOUT_NO_MODIFY_PATH=1 \
    sh "$dist_dir/topolayout-installer.sh"
"$work/home/.cargo/bin/topolayout" layout "$fixture" > "$work/cli.json"

env -i PATH="$PATH" HOME="$work/home" \
    TOPOLAYOUT_FFI_DOWNLOAD_URL="file://$dist_dir" \
    TOPOLAYOUT_FFI_NO_MODIFY_PATH=1 \
    sh "$dist_dir/topolayout-ffi-installer.sh"

# Compile against the shipped header and resolve the installed library by name.
tar -xf "$dist_dir/$archive.tar.xz" -C "$work" "$archive/topolayout.h" "$archive/libtopolayout_ffi.so"
cc -std=c11 -Wall -Wextra -Werror -DDYNAMIC -I"$work/$archive" \
    crates/topolayout-ffi/examples/consumer.c -ldl -o "$work/consumer"
lib_dir="$work/home/.cargo/lib"
cmp "$work/$archive/libtopolayout_ffi.so" "$lib_dir/libtopolayout_ffi.so"
LD_LIBRARY_PATH="$lib_dir" TOPOLAYOUT_LIB=libtopolayout_ffi.so \
    "$work/consumer" < "$fixture" > "$work/layout.json"
jq -e '.version == 1 and (.nodes | length > 0) and (.edges | length > 0)' "$work/layout.json" >/dev/null
cmp "$work/cli.json" "$work/layout.json"
echo "Verified the installed CLI, shared library and packaged header on $host"

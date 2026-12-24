#!/usr/bin/env bash
# Verify the Rust package and stage a native Linux bundle locally. No uploads.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
dest="${CARGO_TARGET_DIR:-target}"
mkdir -p "$dest"
exec 9>"$dest/bench.lock"
flock -n 9 || { echo "Wait for the benchmark before running release checks." >&2; exit 1; }
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --release -- -D warnings
cargo test --locked --workspace --release
cargo doc --locked --workspace --no-deps
cargo build --release --locked -p topolayout -p topolayout-render
for doc in README.md docs/guide.md; do
    rustdoc --test "$doc" --edition 2024 -L "dependency=$dest/release/deps" \
        --extern "topolayout=$dest/release/libtopolayout.rlib" \
        --extern "topolayout_render=$dest/release/libtopolayout_render.rlib"
done
test "$(cargo tree --locked -p topolayout -e normal --prefix none | wc -l)" -eq 1
bash scripts/check-ffi.sh
cargo package -p topolayout --locked "$@"
version=$("$dest/release/topolayout" --version | cut -d' ' -f2)
host=$(rustc -vV | sed -n 's/^host: //p')
name="topolayout-$version-$host"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
bundle="$work/$name"
mkdir -p "$bundle"/{bin,lib,include,examples,licenses}
cp "$dest/release/topolayout" "$bundle/bin/"
cp "$dest/release/libtopolayout_ffi."{a,so} "$bundle/lib/"
cp crates/topolayout-ffi/include/topolayout.h "$bundle/include/"
cp -R examples/input-json examples/input-puml crates/topolayout-ffi/examples/consumer.c "$bundle/examples/"
mkdir -p "$bundle/examples/output-svg"
cp examples/output-svg/19-aggregate.json.svg "$bundle/examples/output-svg/"
cp LICENSE-* "$bundle/licenses/"
cp docs/compatibility.md "$bundle/"
sed 's|](../examples/|](examples/|g' docs/interface.md > "$bundle/interface.md"
cp "$dest/package/topolayout-$version.crate" "$bundle/"
# Save the distribution notices of the exact versions used for these binaries.
python3 - "$bundle/licenses" "$host" <<'PY'
from pathlib import Path
import json,shutil,subprocess,sys
data=json.loads(subprocess.check_output([
    "cargo","metadata","--offline","--locked","--format-version","1","--filter-platform",sys.argv[2]
]))
for package in data["packages"]:
    if not package["source"]:
        continue
    root=Path(package["manifest_path"]).parent
    dest=Path(sys.argv[1])/(package["name"]+"-"+package["version"])
    dest.mkdir()
    for name in ["LICENSE*","COPYING*","NOTICE*","UNLICENSE*"]:
        for f in root.glob(name):
            if f.is_file():
                shutil.copy(f,dest)
    if not list(dest.iterdir()):
        raise SystemExit(f"Missing distribution notices for {package['name']}")
PY
tar -C "$work" -czf "$dest/$name.tar.gz" "$name"
(cd "$dest" && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256" && sha256sum -c "$name.tar.gz.sha256")
# Exercise the extracted files without any dependency on the build directories.
mkdir "$work/check"
tar -xzf "$dest/$name.tar.gz" -C "$work/check"
cd "$work/check/$name"
cc -Iinclude examples/consumer.c lib/libtopolayout_ffi.a -ldl -lpthread -lm -o consumer
cc -Iinclude -DDYNAMIC examples/consumer.c -ldl -o dynamic
for fixture in examples/input-json/*.json; do
    bin/topolayout layout "$fixture" > expected
    ./consumer <"$fixture" | cmp expected -
    TOPOLAYOUT_LIB="$PWD/lib/libtopolayout_ffi.so" ./dynamic <"$fixture" | cmp expected -
done
for fixture in examples/input-puml/*.puml; do
    bin/topolayout layout "$fixture" -o diagram.svg
done
echo "Bundle matched CLI, static and dynamic outputs"

#!/usr/bin/env bash
# Keep the default SDK and SVG renderer independent of third-party packages.
set -euo pipefail
cd "$(dirname "$0")/.."
for features in default render; do
    cargo tree --locked -p topolayout --features "$features" -e normal,build --prefix none |
        awk 'NR > 1 { print "Unexpected dependency: " $0; failed = 1 } END { exit failed }'
done

# Exercise the SDK in isolation before the FFI package enables JSON.
cargo test --release --locked -p topolayout
cargo test --release --locked -p topolayout --features render --test render
cargo test --release --locked -p topolayout --features png --test render
cargo test --release --locked -p topolayout --features json --test json
cargo check --release --locked -p topolayout --features render,json --all-targets
cargo check --release --locked -p topolayout --features png,json --all-targets
cargo test --release --locked -p topolayout --features cli --test cli
cargo test --release --locked --workspace --all-features

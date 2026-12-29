#!/usr/bin/env bash
# Compile isolated consumers and smoke-test path and local Git resolution.
set -euo pipefail
# Use the same pinned CPU as the runtime comparison.
cd "$(dirname "$0")"
source limits.sh
cd ..
root=$PWD
sandbox="$(mktemp -d)"
trap 'rm -rf "$sandbox"' EXIT
mkdir -p "$sandbox"/{src,snapshot}
cat > "$sandbox/Cargo.toml" <<'TOML'
[package]
name = "consumer"
version = "0.0.0"
edition = "2024"
[profile.release]
strip = "symbols"
[dependencies]
TOML
cd "$sandbox"
measure(){
    local before after
    before=$(date +%s%N)
    CARGO_TARGET_DIR="$1" timeout 300 prlimit --as=6442450944 --cpu=240 -- cargo +stable build --offline --release
    after=$(date +%s%N)
    timeout 90 prlimit --as=536870912 --cpu=60 -- "$1/release/consumer" >/dev/null
    printf '%s,%d,%d\n' "$1" "$(((after-before)/1000000))" "$(stat -c %s "$1/release/consumer")"
}
echo 'case,build_ms,executable_bytes'
echo 'fn main(){println!("{}",std::hint::black_box(0.0_f64));}' >src/main.rs
measure baseline
printf 'topolayout = {path="%s/crates/topolayout"}\n' "$root" >>Cargo.toml
cat >src/main.rs <<'RS'
fn main(){
    let mut g=topolayout::Graph::new();
    for node in ["a","b","c"]{g.add_node(node,96.,40.).unwrap();}
    for node in ["b","c"]{g.add_edge("a",node).unwrap();}
    let r=std::hint::black_box(g).layout().unwrap();
    assert_eq!(r.edges.len(),2);
    println!("{}",r.width);
}
RS
measure path
cp -r "$root"/{Cargo.toml,Cargo.lock,README.md,LICENSE-*,crates} snapshot/
# Preserve the CLI test fixtures linked from the package.
mkdir -p snapshot/examples
cp -r "$root/examples/input-json" snapshot/examples/
git -C snapshot init -q
git -C snapshot add .
git -C snapshot -c user.name=Test -c user.email=test@example.invalid commit -qm snapshot
sed -i '$d' Cargo.toml
printf 'topolayout = {git="file://%s/snapshot"}\n' "$sandbox" >>Cargo.toml
cargo +stable run --release >/dev/null
sed -i '$d' Cargo.toml
echo 'merman-layout-shoal = {version="=0.12.1",default-features=false,features=["flat"]}' >>Cargo.toml
cat >src/main.rs <<'RS'
use merman_layout_shoal::*;
fn main(){
    let mut g=Graph::default();
    for i in 0..3{g.nodes.push(NodeSpec::new(Size{width:96.,height:40.},i));}
    for i in 1..3{g.edges.push(EdgeSpec::new(NodeId(0).into(),NodeId(i).into()));}
    let mut opt=Options::default();opt.routing=RoutingStyle::Orthogonal;
    let r=layout(&std::hint::black_box(g),&opt).unwrap();
    assert_eq!(r.edges.len(),2);
    println!("{}",r.geometry.bounds.width);
}
RS
measure shoal

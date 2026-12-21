#!/bin/bash
# Run once from a fresh extraction on Apple Silicon with Rust 1.100.1,
# locally cached dependencies and the two matching Git histories.
# Arguments are the local Scryer and plugins checkouts.
set -euo pipefail
hostrev=4722e8a03a1763dcf773c238991777d874cf0c1e
pluginrev=c8ac2e48f893405f681698083f776c23abf44a11
rtk mkdir clean host
rtk git -C "$1" archive "$hostrev" Cargo.toml crates/scryer-plugin-sdk | rtk proxy tar -xf - -C host
rtk git -C "$2" archive "$pluginrev" indexers/{newznab,torznab,newznab-common} pdk/scryer-plugin-pdk | rtk proxy tar -xf -
for p in newznab torznab; do
 rtk zstd -dq "$1/crates/scryer-plugins/builtins/${p}_indexer.wasm.zst" -o "clean/${p}_indexer.wasm"
done
rtk shasum -a 256 -c fixtures.sha256
rtk python3 generate.py
rtk proxy tee -a indexers/newznab-common/Cargo.toml >/dev/null <<'TOML'

[lib]
path="src/bench.rs"
TOML
rtk python3 prepare.py
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
build_bench(){
 rtk cargo build --offline --locked --release --bin "$@"
}
build_bench nab-runtime
rtk cp "$CARGO_TARGET_DIR/release/nab-runtime" ./speed
build_bench nab-runtime --features alloc-count
rtk cp "$CARGO_TARGET_DIR/release/nab-runtime" ./counts
rtk python3 runs.py verify > verify.log
for kind in alloc batch mem single; do
 rtk python3 runs.py "$kind" > "$kind.jsonl"
done
rtk python3 summarize.py
rtk python3 audit.py
build_bench audit
rtk cp "$CARGO_TARGET_DIR/release/audit" ./audit
{
for p in newznab torznab; do
 rtk ./audit "$p" 100 native search audit
 rtk ./audit "$p" 100 native rss audit
 rtk ./audit "$p" 1000 native rss audit
done
rtk python3 edges.py
} > audit.txt
rtk python3 paired.py
build_bench paired
{
for p in newznab torznab; do
 for task in '100 search' '100 rss' '1000 rss'; do
  rtk "$CARGO_TARGET_DIR/release/paired" "$p" $task
 done
done
} > paired.jsonl
rtk python3 analyze.py
rtk python3 issues.py

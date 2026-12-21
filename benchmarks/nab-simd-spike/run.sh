#!/bin/sh
# Builds the spike and writes every result CSV for one host into results/.
#
#   ./run.sh <host-label> [pin command...]
#
# Examples:
#   ./run.sh aarch64-neon
#   ./run.sh x86_64-avx2-pcore taskset -c 0
#   CONC=0 ./run.sh x86_64-avx2-ecore taskset -c 15
#
# The pin command wraps probe, verify, mem and speed. The 50-thread resident
# memory case (conc) always runs unpinned; CONC=0 skips it.
set -eu
cd "$(dirname "$0")"
HOST=${1:?host label}
shift

./vendor.sh
cargo build --release --locked
cargo build --release --locked --features count --target-dir target/count

"$@" ./target/release/spike probe --host "$HOST" --out results
"$@" ./target/release/spike verify --host "$HOST" --out results
"$@" ./target/count/release/spike mem --host "$HOST" --out results
"$@" ./target/release/spike speed --host "$HOST" --out results
if [ "${CONC:-1}" = 1 ]; then
    ./target/release/spike conc --host "$HOST" --out results
fi

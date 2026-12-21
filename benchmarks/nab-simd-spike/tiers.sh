#!/bin/sh
# x86_64 only: measures each SIMD tier the candidates implement, not only the
# one this CPU selects. Each build fixes simd-json and sonic-rs at compile
# time; SPIKE_X86_CAP caps the runtime dispatch of memchr and simdutf8. Every
# CSV is paired with a tiers-*.csv recording what actually ran.
#
#   ./tiers.sh <label-prefix> <pcore-cpu> <ecore-cpu>
#   e.g. ./tiers.sh x86_64 0 15
set -eu
cd "$(dirname "$0")"
PREFIX=${1:?label prefix}
PCPU=${2:?p-core cpu}
ECPU=${3:?e-core cpu}
./vendor.sh

build() {
    dir=$1 flags=$2
    shift 2
    RUSTFLAGS="$flags" cargo build --release --locked --target-dir "target/$dir" "$@"
}
build t-sse2 "-C target-cpu=x86-64" --no-default-features
build t-ssse3 "-C target-cpu=x86-64 -C target-feature=+ssse3" --no-default-features
build t-sse42 "-C target-cpu=x86-64 -C target-feature=+ssse3,+sse4.1,+sse4.2,+popcnt,+pclmulqdq" --no-default-features
build t-avx2 "-C target-cpu=x86-64-v3 -C target-feature=+pclmulqdq" --no-default-features
build t-sse2-count "-C target-cpu=x86-64" --no-default-features --features count

# tier label, build dir, SPIKE_X86_CAP
set -- scalar t-sse2 scalar  sse2 t-sse2 sse2  ssse3 t-ssse3 ssse3  sse42 t-sse42 sse42  avx2 t-avx2 auto
while [ $# -ge 3 ]; do
    tier=$1 dir=$2 cap=$3
    shift 3
    for core in "pcore:$PCPU" "ecore:$ECPU"; do
        name=${core%%:*} cpu=${core#*:}
        label="$PREFIX-$tier-$name"
        SPIKE_X86_CAP=$cap taskset -c "$cpu" "./target/$dir/release/spike" verify --host "$label" --out results > /dev/null
        SPIKE_X86_CAP=$cap taskset -c "$cpu" "./target/$dir/release/spike" speed --host "$label" --out results > /dev/null
    done
done
# Allocation counts at the two lowest tiers (compare with the auto-tier mem CSV).
for cap in scalar sse2; do
    SPIKE_X86_CAP=$cap taskset -c "$PCPU" ./target/t-sse2-count/release/spike mem --host "$PREFIX-$cap-pcore" --out results > /dev/null
done

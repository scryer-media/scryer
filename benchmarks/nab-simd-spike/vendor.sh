#!/bin/sh
# Materialises vendor/: the crates.io releases of memchr and simdutf8
# (checksums checked) plus *-tier.patch, which add a benchmark-only
# `spike_tier` module to each. SPIKE_X86_CAP=scalar|sse2|ssse3|sse42 caps the
# x86_64 tier their runtime dispatch may pick and `spike_tier::chosen()`
# reports what it picked. Unset, dispatch is upstream's.
set -eu
cd "$(dirname "$0")"
mkdir -p vendor
get() {
    name=$1 ver=$2 sha=$3 patchfile=$4
    dest=vendor/$name-$ver
    [ -f "$dest/.patched" ] && return 0
    curl -sSfL -o "vendor/$name-$ver.crate" "https://static.crates.io/crates/$name/$name-$ver.crate"
    if command -v sha256sum >/dev/null 2>&1; then
        echo "$sha  vendor/$name-$ver.crate" | sha256sum -c -
    else
        echo "$sha  vendor/$name-$ver.crate" | shasum -a 256 -c -
    fi
    rm -rf "$dest"
    tar -xzf "vendor/$name-$ver.crate" -C vendor
    patch -s -p1 -d "$dest" < "$patchfile"
    touch "$dest/.patched"
}
get memchr 2.8.4 4566d79b1fa17cb1520b5ec00f8d8865b2121b8e2e27a6ebbac504f45d86eb36 memchr-tier.patch
get simdutf8 0.1.5 e3a9fe34e3e7a50316060351f37187a3f546bce95496156754b601a5fa71b76e simdutf8-tier.patch

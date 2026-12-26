#!/usr/bin/env bash
# Builds the Scryer server for 64-bit Android: the `scryer` executable for
# aarch64-linux-android, stripped and named libscryer.so, the name an Android
# app ships a native executable under.
#
# Usage: packaging/android/build-server.sh [options]
#   --release            Build the release profile (default rc).
#   --cargo-profile <p>  Cargo profile for the server; dev for a quick build
#                        while iterating on a device.
#   --check              Type-check for Android only; link nothing.
#
# Requires the pinned Rust toolchain with the aarch64-linux-android target and
# the Android SDK with NDK 29.0.14206865. ANDROID_HOME names the SDK;
# ANDROID_NDK_HOME defaults to that NDK in it.
# Output: target/android/server/arm64-v8a/libscryer.so
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
out="$root/target/android"
ndk_version=29.0.14206865
# The lowest Android release the server runs on (Android 10).
api=29
abi=arm64-v8a
triple=aarch64-linux-android

cargo_profile=rc
check_only=0
while (($#)); do
    case "$1" in
        --release) cargo_profile=release ;;
        --cargo-profile) cargo_profile=${2:?--cargo-profile needs a value}; shift ;;
        --check) check_only=1 ;;
        -h|--help) sed -n '2,14p' "$0"; exit 0 ;;
        *) echo "Unknown option $1" >&2; exit 2 ;;
    esac
    shift
done

sdk=${ANDROID_HOME:?"Set ANDROID_HOME to the Android SDK"}
ndk=${ANDROID_NDK_HOME:-$sdk/ndk/$ndk_version}
case "$(uname -s)" in
    Darwin) host=darwin-x86_64 ;;
    Linux) host=linux-x86_64 ;;
    *) echo "Build the Android server on macOS or Linux" >&2; exit 1 ;;
esac
bin="$ndk/toolchains/llvm/prebuilt/$host/bin"
grep -q "Pkg.Revision = ${ndk_version%%.*}\." "$ndk/source.properties" 2>/dev/null \
    || { echo "NDK at $ndk is not NDK ${ndk_version%%.*}" >&2; exit 1; }
clang="$bin/$triple$api-clang"
for tool in "$clang" "$bin"/{llvm-strip,llvm-readelf,llvm-ar,llvm-ranlib}; do
    test -x "$tool" || { echo "Missing build tool $tool" >&2; exit 1; }
done

if command -v rustup >/dev/null; then
    rustc_path=$(rustup which rustc)
    export PATH="${rustc_path%/*}:$PATH"
fi

compat="$out/compat"
mkdir -p "$compat"
# Native dependencies may still ask for libgcc's unwinder by its old name.
# Current NDKs supply those symbols in LLVM libunwind.
echo 'INPUT(-lunwind)' > "$compat/libgcc.a"
# jemalloc's configure looks for target-prefixed tools on PATH whatever Cargo
# is told. Without them the macOS system archiver drops every ELF object and
# leaves an empty library.
ln -sf "$bin/llvm-ar" "$compat/$triple-ar"
ln -sf "$bin/llvm-ranlib" "$compat/$triple-ranlib"
export PATH="$compat:$PATH"

flags=("-Lnative=$compat" "--remap-path-prefix=$HOME=/build")
# LLVM's machine outliner keeps every compiled function in memory until the
# end of a module and only outlines minsize functions, which no profile here
# makes. Off, it halves the peak of a fat-LTO final compile.
flags+=("-Cllvm-args=-enable-machine-outliner=never")
# 64-bit devices may run 16 KB pages: every LOAD segment is aligned to 16 KB
# and jemalloc's compile-time page size is set to match.
flags+=("-Clink-arg=-Wl,-z,max-page-size=16384")
# Atomics use the LSE instructions where the CPU has them, as the NDK's C code
# does.
flags+=("-Ctarget-feature=+outline-atomics")
encoded=$(printf '%s\037' "${flags[@]}")

env_triple=${triple//-/_}
upper=$(echo "$env_triple" | tr '[:lower:]' '[:upper:]')
build_env=(
    "CC_$env_triple=$clang"
    "CXX_$env_triple=$clang++"
    "AR_$env_triple=$bin/llvm-ar"
    "RANLIB_$env_triple=$bin/llvm-ranlib"
    "CFLAGS_$env_triple=-ffile-prefix-map=$HOME=/build"
    "CXXFLAGS_$env_triple=-ffile-prefix-map=$HOME=/build"
    "CARGO_TARGET_${upper}_LINKER=$clang"
    "CARGO_ENCODED_RUSTFLAGS=${encoded%$'\037'}"
    "JEMALLOC_SYS_WITH_LG_PAGE=14"
)

if ((check_only)); then
    env "${build_env[@]}" cargo check --locked --target "$triple" -p scryer --bin scryer
    exit 0
fi

env "${build_env[@]}" \
    cargo build --locked --profile "$cargo_profile" --target "$triple" -p scryer --bin scryer

target_dir=${CARGO_TARGET_DIR:-$root/target}
lib="$out/server/$abi/libscryer.so"
mkdir -p "${lib%/*}"
# Cargo writes the dev profile to a folder named debug.
profile_dir=$cargo_profile
[[ $cargo_profile == dev ]] && profile_dir=debug
"$bin/llvm-strip" -o "$lib" "$target_dir/$triple/$profile_dir/scryer"

header=$("$bin/llvm-readelf" -h "$lib")
grep -q 'Class: *ELF64' <<<"$header" && grep -q 'Machine: *AArch64' <<<"$header" \
    || { echo "$lib is not an AArch64 ELF64 binary" >&2; exit 1; }
# Every LOAD segment must be aligned to at least 16 KB.
loads=0
while read -r type rest; do
    [[ $type == LOAD ]] || continue
    align=${rest##* }
    loads=$((loads + 1))
    ((align >= 16384)) || { echo "$lib has a LOAD segment aligned to $align" >&2; exit 1; }
done < <("$bin/llvm-readelf" -lW "$lib")
((loads)) || { echo "$lib has no LOAD segments" >&2; exit 1; }
if "$bin/llvm-readelf" -dW "$lib" | grep -q 'TEXTREL'; then
    echo "$lib has text relocations" >&2; exit 1
fi
echo "$lib"

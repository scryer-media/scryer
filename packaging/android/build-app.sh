#!/usr/bin/env bash
# Builds the Scryer Android app: the server for 64-bit Android, then the
# Gradle project in apps/scryer-android with the stripped server binary as its
# native library. The app is a debug build signed with the local debug key.
#
# Usage: packaging/android/build-app.sh [options]
#   --prebuilt <dir>     Use <dir>/arm64-v8a/libscryer.so instead of building
#                        the server.
#   --cargo-profile <p>  Cargo profile for the server (default rc).
#   --offline            Pass --offline to Gradle.
#
# Requires what build-server.sh requires, plus JDK 21 and the Android SDK with
# build-tools 36.0.0. JAVA_HOME names the JDK when java is not on PATH. To
# embed the web interface, build apps/scryer-web first and name its dist
# folder in SCRYER_EMBED_UI_DIR.
# Output: target/android/scryer-debug.apk
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
out="$root/target/android"

prebuilt=
server_flags=()
gradle_flags=()
while (($#)); do
    case "$1" in
        --prebuilt) prebuilt=${2:?--prebuilt needs a directory}; shift ;;
        --cargo-profile) server_flags+=(--cargo-profile "${2:?--cargo-profile needs a value}"); shift ;;
        --offline) gradle_flags+=(--offline) ;;
        -h|--help) sed -n '2,17p' "$0"; exit 0 ;;
        *) echo "Unknown option $1" >&2; exit 2 ;;
    esac
    shift
done

: "${ANDROID_HOME:?Set ANDROID_HOME to the Android SDK}"
if [[ -n "${JAVA_HOME:-}" ]]; then export PATH="$JAVA_HOME/bin:$PATH"; fi
command -v java >/dev/null || { echo "java not found; set JAVA_HOME to JDK 21" >&2; exit 1; }

if [[ -n $prebuilt ]]; then
    native=$(cd "$prebuilt" && pwd)
else
    "$root/packaging/android/build-server.sh" ${server_flags[@]+"${server_flags[@]}"}
    native="$out/server"
fi
test -f "$native/arm64-v8a/libscryer.so" || { echo "No arm64-v8a/libscryer.so in $native" >&2; exit 1; }

app="$root/apps/scryer-android"
"$app/gradlew" -p "$app" ${gradle_flags[@]+"${gradle_flags[@]}"} "-PscryerNativeDir=$native" \
    :app:testDebugUnitTest :app:lintDebug :app:assembleDebug

mkdir -p "$out"
cp "$app/app/build/outputs/apk/debug/app-debug.apk" "$out/scryer-debug.apk"
echo "$out/scryer-debug.apk"

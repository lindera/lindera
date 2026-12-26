#!/usr/bin/env bash
#
# Runs the tests of lindera-android, the Android library (#1678), on the
# devices and the emulators that adb lists.
#
# Usage:
#   scripts/test_lindera_android.sh
#
# It runs, in lindera-android:
#
#   - the test of the documentation, and that of the archive of a dictionary
#     in the example, on this machine;
#   - the tests of the library (src/androidTest), on each device, once for
#     each ABI of the library that the device can run: an emulator of API
#     level 26 runs x86_64 and x86, and a newer one x86_64 and arm64-v8a. The
#     crate lindera-java is built with the features `test-hooks`, whose native
#     methods the tests call, and `embed-ipadic`;
#   - the tests of the example (example/), an app that R8 shrank, on each
#     device, from an app of their own (example-test/), which serves the
#     dictionary to the example;
#   - the files of a release, with the AAR for every ABI, made and checked
#     (scripts/package_lindera_android.sh).
#
# The results are counted here: Gradle ends with success when the process of
# the tests of an app crashes before the first test. A test that fails or is
# skipped, or a device that ran none, fails the run.
#
# Needs a JDK (17 or later), cargo-ndk, the Rust targets of the four ABIs and
# the Android SDK (ANDROID_HOME) with what lindera-android/build.gradle.kts
# names, and a device or an emulator of API level 26 or later. Runs from the
# workspace root.
#
# Environment:
#   ANDROID_SERIAL            The devices to run the tests on, by the serial
#                             numbers of adb, with commas between them.
#                             Default: every device.
#   LINDERA_ANDROID_PACKAGES  The directory of the files of a release, which
#                             release.yml publishes. Default:
#                             target/android-packages.
#   LINDERA_BUILD_DICTIONARY_CACHE_DIR
#                             Where the builds keep IPADIC, which the tests
#                             need. Default: target/dictionary-cache.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

if [ -z "${ANDROID_HOME:-}" ]; then
  echo "error: ANDROID_HOME, the directory of the Android SDK, is not set" >&2
  exit 1
fi
adb="$ANDROID_HOME/platform-tools/adb"

# The devices to run the tests on: those of ANDROID_SERIAL, or all.
serials="$(tr ',' '\n' <<< "${ANDROID_SERIAL:-}")"
if [ -z "$serials" ]; then
  serials="$("$adb" devices | awk '$2 == "device" { print $1 }')"
fi
if [ -z "$serials" ]; then
  "$adb" devices >&2
  echo "error: no device or emulator is connected" >&2
  exit 1
fi

property() { # <serial> <name>
  "$adb" -s "$1" shell getprop "$2" < /dev/null | tr -d '\r'
}

devices=0
primary=""        # The first ABI of each device, which its apps are of.
declare -A runs   # For each ABI, the devices that run it, with commas.
while IFS= read -r serial; do
  abis="$(property "$serial" ro.product.cpu.abilist)"
  echo "--- $serial: API level $(property "$serial" ro.build.version.sdk), $abis ---"
  devices=$((devices + 1))
  case ",$primary," in
  *",${abis%%,*},"*) ;;
  *) primary="${primary:+$primary,}${abis%%,*}" ;;
  esac
  for abi in arm64-v8a armeabi-v7a x86_64 x86; do
    case ",$abis," in
    *",$abi,"*) runs[$abi]="${runs[$abi]:+${runs[$abi]},}$serial" ;;
    esac
  done
done <<< "$serials"

gradle() {
  lindera-android/gradlew -p lindera-android --console=plain "$@"
}

# Counts the tests of a directory of results, which are of <runs> runs, and
# empties it.
count() { # <what> <directory> <runs>
  python3 - "$@" <<'PYTHON'
import pathlib
import shutil
import sys
import xml.etree.ElementTree as ET

what, directory, runs = sys.argv[1], pathlib.Path(sys.argv[2]), int(sys.argv[3])
files = sorted(directory.rglob("TEST-*.xml"))
if len(files) != runs:
    sys.exit(f"error: {what}: {len(files)} files of results in {directory}, not {runs}")
total = 0
for file in files:
    cases = list(ET.parse(file).getroot().iter("testcase"))
    if not cases:
        sys.exit(f"error: {what}: no test ran ({file.name})")
    for case in cases:
        for problem in ("failure", "error", "skipped"):
            found = case.find(problem)
            if found is not None:
                name = f"{case.get('classname')}.{case.get('name')}"
                sys.exit(f"error: {what}: {name}: {problem} ({file.name})\n{found.text or ''}")
    total += len(cases)
print(f"--- {what}: {total} tests passed, in {runs} runs ---")
shutil.rmtree(directory)
PYTHON
}

# The results of an earlier run would be counted with those of this one.
docs="lindera-android/build/test-results/testDebugUnitTest"
archive="lindera-android/example/build/test-results/testDebugUnitTest"
library="lindera-android/build/outputs/androidTest-results/connected"
example="lindera-android/example-test/build/outputs/androidTest-results/connected"
rm -rf "$docs" "$archive" "$library" "$example"

# The Gradle builds end with an error for a test that fails; the results are
# counted all the same, which says which.
status=0
gradle -Plindera.abis="$primary" :testDebugUnitTest :example:testDebugUnitTest || status=$?
count "the documentation" "$docs" 1
count "the archive of a dictionary" "$archive" 1
[ "$status" = 0 ] || exit "$status"

# An app of one ABI runs as that ABI, on a device that has others too.
for abi in "${!runs[@]}"; do
  ANDROID_SERIAL="${runs[$abi]}" gradle -Plindera.abis="$abi" \
    -Pandroid.testInstrumentationRunnerArguments.abi="$abi" :connectedDebugAndroidTest || status=$?
  commas="${runs[$abi]//[^,]/}"
  count "the library, $abi on ${runs[$abi]}" "$library" "$((${#commas} + 1))"
  [ "$status" = 0 ] || exit "$status"
done

# An older Android does not install the app, or that of its tests, over one
# that is there: one that a developer installed to try the example, or that a
# run cut short left.
gradle -Plindera.abis="$primary" -Plindera.dictionaryUrl=http://localhost:8765 \
  :example:uninstallRelease :example-test:uninstallRelease \
  :example-test:connectedReleaseAndroidTest || status=$?
count "the example" "$example" "$devices"
[ "$status" = 0 ] || exit "$status"

# No test sees that R8 removed the field that keeps an object reachable during
# a call (Cleaners.keepReachable): the cleaner would have to run at that
# moment. R8 lists what it removed, by class.
usage="lindera-android/example/build/outputs/mapping/release/usage.txt"
if ! awk '
  /^[^ ]/ { cleaners = ($0 == "dev.lindera.Cleaners:"); if (/^dev\.lindera\./) library = 1 }
  cleaners && / kept$/ { removed = 1 }
  END { exit removed || !library }' "$usage"; then
  echo "error: R8 removed the field kept of dev.lindera.Cleaners, or $usage does not list the library" >&2
  exit 1
fi

# The files of a release, with the AAR for every ABI.
scripts/package_lindera_android.sh "${LINDERA_ANDROID_PACKAGES:-target/android-packages}"

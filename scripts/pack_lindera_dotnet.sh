#!/usr/bin/env bash
#
# Makes the package Lindera of a release: the library of the C API of each
# of the six targets of the archives (scripts/build_lindera_c_archive.sh)
# goes into runtimes/<rid>/native/, and `dotnet pack` writes the package and
# its symbol package (#1541). release.yml runs it in package-lindera-dotnet.
#
# Usage:
#   scripts/pack_lindera_dotnet.sh <archives> <version> <output>
#
# Example:
#   scripts/pack_lindera_dotnet.sh dist 1.2.3 target/dotnet-release
#
# <archives> is a directory with the six archives of a release,
# lindera-c-<target>-<version>.zip. <version> is the version of Lindera,
# which the package must have: the version of Lindera.csproj, which
# scripts/bump-up-version.sh writes. <output> is the directory the package
# (Lindera.<version>.nupkg) and the symbol package (.snupkg) are written to.
#
# It fails when an archive is missing or has no library, and when the
# package does not have the version, or does not have exactly the six
# libraries, each in the directory of its runtime, next to the assembly, its
# documentation and the README.
#
# Needs the .NET SDK 10 or later and Python 3, to read the zip files. Runs
# from the workspace root, on Linux and on macOS.
#
# Environment:
#   DOTNET  The dotnet command. Default: dotnet.

set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Usage: $(basename "$0") <archives> <version> <output>" >&2
  exit 1
fi

archives=$1
version=$2
output=$3
dotnet="${DOTNET:-dotnet}"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

if [ ! -d "$archives" ]; then
  echo "error: $archives is not a directory" >&2
  exit 1
fi

# The paths are read before the directory changes: they may be relative.
archives="$(cd "$archives" && pwd)"
mkdir -p "$output"
output="$(cd "$output" && pwd)"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
work="$(pwd)/target/dotnet-pack"
rm -rf "$work"
mkdir -p "$work"

# The six targets, with the runtime identifier of each and where its library
# is in its archive: those of scripts/check_lindera_dotnet_package.sh.
targets=(
  "x86_64-unknown-linux-gnu linux-x64 lib/liblindera.so"
  "aarch64-unknown-linux-gnu linux-arm64 lib/liblindera.so"
  "x86_64-apple-darwin osx-x64 lib/liblindera.dylib"
  "aarch64-apple-darwin osx-arm64 lib/liblindera.dylib"
  "x86_64-pc-windows-msvc win-x64 bin/lindera.dll"
  "aarch64-pc-windows-msvc win-arm64 bin/lindera.dll"
)
for entry in "${targets[@]}"; do
  read -r target rid file <<< "$entry"
  zip="$archives/lindera-c-$target-$version.zip"
  if [ ! -f "$zip" ]; then
    echo "error: there is no archive $zip" >&2
    exit 1
  fi
  python3 - "$zip" "lindera-c-$target-$version/$file" "$work/runtimes/$rid/native" <<'PYTHON'
import os
import shutil
import sys
import zipfile

archive, member, directory = sys.argv[1:]
with zipfile.ZipFile(archive) as zip_file:
    if member not in zip_file.namelist():
        sys.exit(f"error: {archive} has no {member}")
    os.makedirs(directory, exist_ok=True)
    with zip_file.open(member) as source, open(os.path.join(directory, os.path.basename(member)), "wb") as target:
        shutil.copyfileobj(source, target)
PYTHON
done

"$dotnet" pack lindera-dotnet/src/Lindera/Lindera.csproj -c Release -o "$work/feed" \
  -p:LinderaRuntimesDir="$work/runtimes" > "$work/pack.log" 2>&1 || {
  cat "$work/pack.log"
  echo "error: dotnet pack failed" >&2
  exit 1
}
package="$work/feed/Lindera.$version.nupkg"
symbols="$work/feed/Lindera.$version.snupkg"
if [ ! -f "$package" ] || [ ! -f "$symbols" ]; then
  ls -la "$work/feed"
  echo "error: the package of $version and its symbol package were not written: the version of Lindera.csproj is not $version" >&2
  exit 1
fi

# The files of the package: the assembly with its documentation, the README,
# and the six libraries, alone.
python3 - "$package" "${targets[@]}" <<'PYTHON'
import os
import sys
import zipfile

package, targets = sys.argv[1], sys.argv[2:]
libraries = set()
for entry in targets:
    _, rid, file = entry.split()
    libraries.add(f"runtimes/{rid}/native/{os.path.basename(file)}")
with zipfile.ZipFile(package) as nupkg:
    names = sorted(n for n in nupkg.namelist() if not n.endswith("/"))
print("\n".join(f"  {n}" for n in names))
needed = {"lib/net10.0/Lindera.DotNet.dll", "lib/net10.0/Lindera.DotNet.xml", "README.md"} | libraries
missing = needed - set(names)
others = sorted(n for n in names if n.startswith("runtimes/") and n not in libraries)
if missing or others:
    sys.exit(f"error: the package lacks {sorted(missing)} or has other libraries {others}")
PYTHON

cp "$package" "$symbols" "$output/"
echo "--- the package Lindera $version has the libraries of the six targets: $output/$(basename "$package") ---"

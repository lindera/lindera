#!/usr/bin/env bash
#
# Checks that a .NET program uses the package Lindera as the installation
# page says: the package is made with the library of the C API of one
# target, a project of its own adds it, and the example of the Quick Start
# (lindera-dotnet/examples/Tokenize) runs with a dictionary (#1541).
#
# Usage:
#   scripts/check_lindera_dotnet_package.sh <library> <target> <dictionary>
#
# Examples:
#   scripts/check_lindera_dotnet_package.sh \
#     target/capi/dist/lindera-c-x86_64-unknown-linux-gnu-1.2.3.zip \
#     x86_64-unknown-linux-gnu \
#     target/capi/archive-check/build/output/shared/built
#   scripts/check_lindera_dotnet_package.sh target/capi/stage-dotnet x86_64-unknown-linux-gnu embedded://ipadic
#
# <library> is an archive of a release, which
# scripts/build_lindera_c_archive.sh wrote for the system this machine runs
# and which is extracted, or a directory the library is installed in, with
# the files of an archive (scripts/test_lindera_dotnet.sh passes the one of
# the tests).
#
# <dictionary> is a directory that holds a built dictionary, or
# `embedded://<name>`. The library of an archive has no embedded dictionary:
# the check of the archive (scripts/check_lindera_c_archive.sh) builds the
# one of resources/connection_id_mapping where the first example shows. The
# text that is tokenized is 東京都, which both that dictionary and IPADIC
# read as 東京 and 都.
#
# The package has the library in runtimes/<rid>/native/, and the program is
# run with nothing set: .NET finds the library there. It is then published
# for the runtime of the target, which puts the library next to the program,
# and run from there. Then the program runs twice with LINDERA_LIBRARY_FILE:
# with a file that is not there it must fail and name the file, and with the
# library it must run.
#
# The package is made from the archive by default. LINDERA_DOTNET_SOURCE
# takes it from elsewhere: `feed`, a directory with the package of a release
# (scripts/pack_lindera_dotnet.sh wrote it, with the libraries of the six
# targets), or `nuget`, nuget.org, as a user gets it. The archive is still
# what LINDERA_LIBRARY_FILE names in the last check.
#
# Needs the .NET SDK 10 or later, Python 3 to read the zip files, and
# nuget.org, for the packs of .NET that publishing for a runtime may need.
# Runs from the workspace root, on Linux, on macOS and on Windows (Git Bash).
#
# Environment:
#   DOTNET                  The dotnet command. Default: dotnet.
#   LINDERA_DOTNET_SOURCE   Where the package comes from: `pack` (made from
#                           the archive), `feed` or `nuget`. Default: pack.
#   LINDERA_DOTNET_FEED     With `feed`, the directory of the package
#                           (Lindera.<version>.nupkg).
#   LINDERA_DOTNET_VERSION  With `nuget`, the version of the package.

set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Usage: $(basename "$0") <library> <target> <dictionary>" >&2
  exit 1
fi

archive=$1
target=$2
dictionary=$3
dotnet="${DOTNET:-dotnet}"
source="${LINDERA_DOTNET_SOURCE:-pack}"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

case "$source" in
  pack) ;;
  feed)
    if [ -z "${LINDERA_DOTNET_FEED:-}" ] || [ ! -d "$LINDERA_DOTNET_FEED" ]; then
      echo "error: LINDERA_DOTNET_SOURCE=feed needs LINDERA_DOTNET_FEED, the directory of the package" >&2
      exit 1
    fi
    ;;
  nuget)
    if [ -z "${LINDERA_DOTNET_VERSION:-}" ]; then
      echo "error: LINDERA_DOTNET_SOURCE=nuget needs LINDERA_DOTNET_VERSION" >&2
      exit 1
    fi
    ;;
  *)
    echo "error: LINDERA_DOTNET_SOURCE is $source, none of pack, feed and nuget" >&2
    exit 1
    ;;
esac

if [ ! -f "$archive" ] && [ ! -d "$archive" ]; then
  echo "error: $archive is neither an archive nor a directory" >&2
  exit 1
fi
case "$dictionary" in
  embedded://*) ;;
  *)
    if [ ! -d "$dictionary" ]; then
      echo "error: $dictionary is not a directory" >&2
      exit 1
    fi
    ;;
esac

# The runtime identifier of the target, and where its library is in an
# archive.
case "$target" in
  x86_64-unknown-linux-gnu) rid=linux-x64 file=lib/liblindera.so ;;
  aarch64-unknown-linux-gnu) rid=linux-arm64 file=lib/liblindera.so ;;
  x86_64-apple-darwin) rid=osx-x64 file=lib/liblindera.dylib ;;
  aarch64-apple-darwin) rid=osx-arm64 file=lib/liblindera.dylib ;;
  x86_64-pc-windows-msvc) rid=win-x64 file=bin/lindera.dll ;;
  aarch64-pc-windows-msvc) rid=win-arm64 file=bin/lindera.dll ;;
  *)
    echo "error: the package has no library for $target" >&2
    exit 1
    ;;
esac

# The first of python3 and python that runs as Python 3: on Windows, python3
# can be a stub that is found and runs nothing.
python=""
for candidate in python3 python; do
  if "$candidate" -c 'import sys; sys.exit(sys.version_info[0] != 3)' > /dev/null 2>&1; then
    python=$candidate
    break
  fi
done
if [ -z "$python" ]; then
  echo "error: Python 3 is needed to read the zip files" >&2
  exit 1
fi

# The paths are read before the directory changes: they may be relative.
if [ -d "$archive" ]; then
  archive="$(cd "$archive" && (pwd -W 2>/dev/null || pwd))"
else
  archive="$(cd "$(dirname "$archive")" && (pwd -W 2>/dev/null || pwd))/$(basename "$archive")"
fi
case "$dictionary" in
  embedded://*) ;;
  *) dictionary="$(cd "$dictionary" && (pwd -W 2>/dev/null || pwd))" ;;
esac
if [ "$source" = feed ]; then
  feed_dir="$(cd "$LINDERA_DOTNET_FEED" && (pwd -W 2>/dev/null || pwd))"
fi
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
work="$root/target/capi/dotnet-package-check"

rm -rf "$work"
mkdir -p "$work/extracted" "$work/runtimes/$rid/native" "$work/feed" "$work/app"
if [ -d "$archive" ]; then
  name="$(basename "$archive")"
  prefix="$archive"
else
  name="$(basename "$archive" .zip)"
  prefix="$work/extracted/$name"
  "$python" - "$archive" "$work/extracted" <<'PYTHON'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as archive:
    archive.extractall(sys.argv[2])
PYTHON
fi
if [ ! -f "$prefix/$file" ]; then
  echo "error: $prefix has no $file" >&2
  exit 1
fi
cp "$prefix/$file" "$work/runtimes/$rid/native/"

# ── The package ─────────────────────────────────────────────────────────────
# Made from the archive, with the library of the target alone; or the package
# of a release, which has the library of each target; or the one of nuget.org.
case "$source" in
  pack)
    "$dotnet" pack lindera-dotnet/src/Lindera/Lindera.csproj -c Release -o "$work/feed" \
      -p:LinderaRuntimesDir="$work/runtimes" > "$work/pack.log" 2>&1 || {
      cat "$work/pack.log"
      echo "error: dotnet pack failed" >&2
      exit 1
    }
    ;;
  feed) cp "$feed_dir"/Lindera.*.nupkg "$work/feed/" ;;
esac
if [ "$source" = nuget ]; then
  version="$LINDERA_DOTNET_VERSION"
  echo "--- $name: the package Lindera $version is taken from nuget.org ---"
else
  package="$(cd "$work/feed" && ls Lindera.*.nupkg | grep -v '\.symbols\.' | head -1)"
  version="${package#Lindera.}"
  version="${version%.nupkg}"
  if [ -z "$package" ] || { [ "$source" = pack ] && [ ! -f "$work/feed/Lindera.$version.snupkg" ]; }; then
    ls -la "$work/feed"
    echo "error: there is no package (and, made here, no symbol package)" >&2
    exit 1
  fi

  # The files of the package: the assembly with its documentation, the
  # README, and the library of the target; alone when the package was made
  # here.
  "$python" - "$work/feed/$package" "$rid" "$(basename "$file")" "$source" <<'PYTHON'
import sys
import zipfile

package, rid, library, source = sys.argv[1:]
with zipfile.ZipFile(package) as nupkg:
    names = sorted(n for n in nupkg.namelist() if not n.endswith("/"))
print("\n".join(f"  {n}" for n in names))
needed = {"lib/net10.0/Lindera.DotNet.dll", "lib/net10.0/Lindera.DotNet.xml", "README.md", f"runtimes/{rid}/native/{library}"}
missing = needed - set(names)
others = [n for n in names if n.startswith("runtimes/") and n != f"runtimes/{rid}/native/{library}"]
if missing or (source == "pack" and others):
    sys.exit(f"error: the package lacks {sorted(missing)} or has other libraries {others}")
PYTHON
  echo "--- $name: the package Lindera $version has the library for $rid ---"
fi

# ── A program of its own ────────────────────────────────────────────────────
# A project with nothing of this repository: an empty Directory.Build.props
# stops MSBuild from reading those of the directories above, and the packages
# go to a cache of their own. Lindera comes from the local feed alone; the
# packs of .NET that publishing for a runtime needs come from nuget.org.
cat > "$work/Directory.Build.props" <<'XML'
<Project />
XML
# With LINDERA_DOTNET_SOURCE=nuget, Lindera comes from nuget.org too, and
# there is no local feed: NuGet refuses a source that no pattern maps to.
if [ "$source" = nuget ]; then
  local_source=""
  local_mapping=""
  nuget_pattern='<package pattern="Lindera" />'
else
  local_source='<add key="local" value="../feed" />'
  local_mapping='<packageSource key="local"><package pattern="Lindera" /></packageSource>'
  nuget_pattern=""
fi
cat > "$work/app/nuget.config" <<XML
<?xml version="1.0" encoding="utf-8"?>
<configuration>
  <packageSources>
    <clear />
    $local_source
    <add key="nuget.org" value="https://api.nuget.org/v3/index.json" />
  </packageSources>
  <packageSourceMapping>
    $local_mapping
    <packageSource key="nuget.org">
      $nuget_pattern
      <package pattern="Microsoft.*" />
      <package pattern="runtime.*" />
    </packageSource>
  </packageSourceMapping>
</configuration>
XML
cat > "$work/app/Tokenize.csproj" <<XML
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="Lindera" Version="$version" />
  </ItemGroup>
</Project>
XML
cp lindera-dotnet/examples/Tokenize/Program.cs "$work/app/"
export NUGET_PACKAGES="$work/packages"
"$dotnet" build "$work/app/Tokenize.csproj" -c Release -o "$work/app/out" > "$work/build.log" 2>&1 || {
  cat "$work/build.log"
  echo "error: the program did not build with the package" >&2
  exit 1
}
program="$work/app/out/Tokenize.dll"

# Runs the command given (the variables, then the program), and checks what
# it prints: two tokens, each with its details, and the end. The details
# after the first fields are those of the dictionary.
tab="$(printf '\t')"
run_program() {
  local printed line
  local lines=()
  printed="$("$@" "$dictionary" 東京都 | tr -d '\r')"
  echo "$printed"
  while IFS= read -r line; do
    lines+=("$line")
  done <<< "$printed"
  if [ "${#lines[@]}" -ne 3 ] ||
    [[ "${lines[0]}" != "東京${tab}名詞,固有名詞,地域,一般,"* ]] ||
    [[ "${lines[1]}" != "都${tab}名詞,"* ]] ||
    [ "${lines[2]}" != "EOS" ]; then
    echo "error: the program did not print the tokens 東京 and 都 with their details, then EOS" >&2
    exit 1
  fi
}
run_program env -u LINDERA_LIBRARY_FILE -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH "$dotnet" "$program"
echo "--- $name: a .NET program added the package and ran ---"

# Published for the runtime of the target, the program has the library next
# to it, in one directory with the assembly of the package. On Windows,
# whose file names ignore case, an assembly Lindera.dll would be the file of
# the library lindera.dll there.
published="$work/app/published"
"$dotnet" publish "$work/app/Tokenize.csproj" -c Release -r "$rid" --self-contained false -o "$published" > "$work/publish.log" 2>&1 || {
  cat "$work/publish.log"
  echo "error: the program was not published for $rid" >&2
  exit 1
}
if [ ! -f "$published/$(basename "$file")" ]; then
  ls -la "$published"
  echo "error: the published program has no $(basename "$file") next to it" >&2
  exit 1
fi
executable="$published/Tokenize"
[ -f "$executable.exe" ] && executable="$executable.exe"
run_program env -u LINDERA_LIBRARY_FILE -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH "$executable"
echo "--- $name: the program published for $rid ran ---"

# LINDERA_LIBRARY_FILE names the library to load instead of that of the
# package: a file that is not there is an error that names it, and the
# library of the archive runs.
missing="$work/no-such-library"
if failed="$(env LINDERA_LIBRARY_FILE="$missing" "$dotnet" "$program" "$dictionary" 東京都 2>&1)"; then
  echo "$failed"
  echo "error: the program ran with LINDERA_LIBRARY_FILE naming a file that is not there" >&2
  exit 1
fi
if ! grep -q "no-such-library" <<< "$failed"; then
  echo "$failed"
  echo "error: the failure does not name the file of LINDERA_LIBRARY_FILE" >&2
  exit 1
fi
run_program env LINDERA_LIBRARY_FILE="$prefix/$file" "$dotnet" "$program"
echo "--- $name: LINDERA_LIBRARY_FILE chooses the library ---"

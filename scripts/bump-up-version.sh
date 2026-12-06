#!/usr/bin/env bash
#
# Bumps the Lindera version across every file that hardcodes it and cannot
# derive it dynamically from the workspace root Cargo.toml (which stays the
# single source of truth for everything else: per-crate Cargo.toml files via
# `version = { workspace = true }`, lindera-python's pyproject.toml via
# `dynamic = ["version"]`, and the Makefile via `cargo metadata`).
#
# Usage:
#   scripts/bump-up-version.sh <new-version>
#
# Example:
#   scripts/bump-up-version.sh 1.2.3

set -euo pipefail

usage() {
  echo "Usage: $(basename "$0") <new-version>" >&2
  echo "Example: $(basename "$0") 1.2.3" >&2
  exit 1
}

if [[ $# -ne 1 ]]; then
  usage
fi

NEW_VERSION="$1"

if ! [[ "$NEW_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "error: '$NEW_VERSION' is not a valid version (expected X.Y.Z)" >&2
  exit 1
fi

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

CURRENT_VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)"
if [[ -z "$CURRENT_VERSION" ]]; then
  echo "error: could not determine the current version from Cargo.toml" >&2
  exit 1
fi
if [[ "$CURRENT_VERSION" == "$NEW_VERSION" ]]; then
  echo "error: current version is already $NEW_VERSION" >&2
  exit 1
fi

echo "Bumping version: $CURRENT_VERSION -> $NEW_VERSION"

# Escaped for use inside a sed search pattern (the only special BRE
# character a X.Y.Z version string can contain is '.').
CURRENT_RE="${CURRENT_VERSION//./\\.}"

# --- Cargo.toml: workspace.package.version + every internal lindera-* pin ---
sed -i \
  -e "s/^version = \"$CURRENT_RE\"\$/version = \"$NEW_VERSION\"/" \
  -e "s/^\(lindera[a-z-]* = { version = \"\)$CURRENT_RE\(\"\)/\1$NEW_VERSION\2/" \
  Cargo.toml

# --- Cargo.lock: version field of every lindera-owned workspace member ---
# Path dependencies have no `source` line, so `version` always directly
# follows `name` for these entries.
sed -i "/^name = \"lindera/{n;s/^version = \"$CURRENT_RE\"\$/version = \"$NEW_VERSION\"/}" Cargo.lock

# --- lindera-ruby/Cargo.toml: exact `=X.Y.Z` pins on lindera crates ---
# The gem compiles against crates.io at install time, so lindera-ruby pins the
# release it ships with instead of inheriting the workspace requirement.
sed -i "s/^\(lindera[a-z-]* = { version = \"=\)$CURRENT_RE\(\"\)/\1$NEW_VERSION\2/" lindera-ruby/Cargo.toml

# --- lindera-ruby/lindera.gemspec ---
# No `^` anchor: the assignment is indented inside the `Gem::Specification.new`
# block, not at the start of the line. Single quotes, which RuboCop
# (`make lint-lindera-ruby`) keeps the gemspec's string literals in.
sed -i "s/\(spec\.version = '\)$CURRENT_RE\('\)/\1$NEW_VERSION\2/" lindera-ruby/lindera.gemspec

# --- lindera-c: the version constants of the header ---
# cbindgen copies the constants of lindera-c/src/version.rs into
# lindera-c/include/lindera.h as literals, so both files have the three
# numbers. The build of lindera-c fails when the constants are not the
# version of the workspace, and the header check of the CI when the header
# is not what cbindgen makes of the sources.
IFS=. read -r NEW_MAJOR NEW_MINOR NEW_PATCH <<<"$NEW_VERSION"
sed -i \
  -e "s/^\(pub const LINDERA_VERSION_MAJOR: u32 = \)[0-9]*;\$/\1$NEW_MAJOR;/" \
  -e "s/^\(pub const LINDERA_VERSION_MINOR: u32 = \)[0-9]*;\$/\1$NEW_MINOR;/" \
  -e "s/^\(pub const LINDERA_VERSION_PATCH: u32 = \)[0-9]*;\$/\1$NEW_PATCH;/" \
  lindera-c/src/version.rs
sed -i \
  -e "s/^\(#define LINDERA_VERSION_MAJOR \)[0-9]*\$/\1$NEW_MAJOR/" \
  -e "s/^\(#define LINDERA_VERSION_MINOR \)[0-9]*\$/\1$NEW_MINOR/" \
  -e "s/^\(#define LINDERA_VERSION_PATCH \)[0-9]*\$/\1$NEW_PATCH/" \
  lindera-c/include/lindera.h

# --- lindera-go: the version of the module ---
# The module has the version of Lindera (its tag, lindera-go/v<version>, is
# made by release.yml), in two places: ModuleVersion, and the three numbers
# cgo compares the header of the C library with. A test of lindera-go fails
# when they disagree, or disagree with the path of go.mod.
sed -i "s/^const ModuleVersion = \"$CURRENT_RE\"\$/const ModuleVersion = \"$NEW_VERSION\"/" lindera-go/version.go
sed -i \
  -e "s/^\(#define LINDERA_GO_VERSION_MAJOR \)[0-9]*\$/\1$NEW_MAJOR/" \
  -e "s/^\(#define LINDERA_GO_VERSION_MINOR \)[0-9]*\$/\1$NEW_MINOR/" \
  -e "s/^\(#define LINDERA_GO_VERSION_PATCH \)[0-9]*\$/\1$NEW_PATCH/" \
  lindera-go/cgo.go

# --- lindera-go: the path of the module, when the major version changes ---
# The path of a Go module ends with /v<major> from v2 on, so a new major
# version is another path: go.mod, the imports of the examples and of the
# tests, and the pages and the READMEs that name it. git grep lists the
# tracked files that have the path, but the changelogs, which keep it as
# history.
CURRENT_MAJOR="${CURRENT_VERSION%%.*}"
if [[ "$NEW_MAJOR" != "$CURRENT_MAJOR" ]]; then
  GO_PATH_RE="github\.com/lindera/lindera/lindera-go/v$CURRENT_MAJOR"
  git grep -lz -E "$GO_PATH_RE([^0-9.]|\$)" -- . ':(exclude,glob)**/CHANGES.md' ':(exclude,glob)**/CHANGELOG.md' |
    xargs -0 -r sed -i -E "s#$GO_PATH_RE([^0-9.]|\$)#github.com/lindera/lindera/lindera-go/v$NEW_MAJOR\1#g"
fi

# --- lindera-dotnet: the version of the package ---
# The package Lindera has the version of Lindera. A test of lindera-dotnet
# fails when it disagrees with the version of the library, and another when
# it disagrees with the version of the header.
sed -i "s#^\(    <Version>\)$CURRENT_RE\(</Version>\)\$#\1$NEW_VERSION\2#" lindera-dotnet/src/Lindera/Lindera.csproj

# --- lindera-java: the version of the jar ---
# The jar dev.lindera:lindera has the version of Lindera: the native library
# refuses to load with a Java library of another version, and the release of
# Maven Central checks it (scripts/pack_lindera_java.sh). Only the version of
# the project, which is indented by two spaces: those of the dependencies and
# the plugins are deeper.
sed -i "s#^\(  <version>\)$CURRENT_RE\(</version>\)\$#\1$NEW_VERSION\2#" lindera-java/pom.xml

# --- lindera-nodejs/index.js: NAPI-generated binding-version guard ---
# Regenerated by `napi build`, but a version bump alone changes nothing else
# in this file, so a literal substitution reproduces the same output.
sed -i "s/$CURRENT_RE/$NEW_VERSION/g" lindera-nodejs/index.js

# --- docs: sample `version()` output in the WASM tokenizer API guide ---
# Only the `console.log(version())` example line: the pages also mention
# past releases (e.g. which release's ko-dic ships no space-penalty rules),
# and those must not follow the version.
sed -i "/console\.log(version())/s/$CURRENT_RE/$NEW_VERSION/" docs/src/lindera-wasm/tokenizer_api.md
sed -i "/console\.log(version())/s/$CURRENT_RE/$NEW_VERSION/" docs/ja/src/lindera-wasm/tokenizer_api.md

# --- docs: output and examples whose only variable part is the version ---
# What a reader of the released version sees (#1497). Each `sed` picks its
# lines by their form and replaces the version on them only, as above: the
# same pages say what earlier versions did, and those lines must stay. A line
# that is reworded so that it is no longer picked is not replaced, and shows
# up in the list at the end of this script.
#
# Output that a release alone decides (the SHA-256 of the archive of the model
# in lindera-dependency/model_file.md) is not here: the page says which
# release it is from.
for book in docs/src docs/ja/src; do
  # The rows of the tables of `lindera dictionary list` and `lindera
  # dependency list`, and the URL `lindera dictionary download` prints.
  sed -i \
    -e "/^[a-z-]\+ \+$CURRENT_RE \+ok /s/$CURRENT_RE/$NEW_VERSION/" \
    -e "/^Downloading https:/s/$CURRENT_RE/$NEW_VERSION/g" \
    "$book/lindera-cli/commands.md"
  # The warnings of a build script, and the URL a build downloads from a mirror.
  sed -i \
    -e "/^warning: lindera-[a-z-]*@$CURRENT_RE:/s/$CURRENT_RE/$NEW_VERSION/" \
    -e "/^https:\/\/mirror\.example\//s/$CURRENT_RE/$NEW_VERSION/g" \
    "$book/getting_started/environment_variables.md"
  # The example of the name of an archive and of the pin of a published crate.
  sed -i "/lindera-ipadic-$CURRENT_RE\.zip/s/$CURRENT_RE/$NEW_VERSION/g" \
    "$book/development/dictionary_release.md"
done

# --- package.json files: edit structurally via jq (same idiom as the
# --- Makefile's own wasm-package-json version sync) to avoid formatting risk.
for pkg_json in lindera-nodejs/package.json lindera-wasm/example/package.json; do
  tmp="$(mktemp)"
  jq --arg v "$NEW_VERSION" '.version = $v' "$pkg_json" > "$tmp"
  mv "$tmp" "$pkg_json"
done

# --- Sanity check: Cargo.lock must still agree with Cargo.toml ---
cargo metadata --locked --format-version=1 >/dev/null

# --- Safety net: list what still mentions the old version, so this script
# --- can be extended before a line that should follow the version is missed.
# --- scripts/version_mentions.py looks at tracked files only (never build
# --- artifacts, .gitignore'd vendored reference code or generated docs
# --- output), leaves out the changelogs, which keep old versions as history,
# --- and this script's own usage example, and lists each mention with its
# --- line: first those in code blocks, manifests and sources, then those in
# --- the sentences of the documentation, which as a rule say what a version
# --- did. It is a warning: a version bump is not stopped by it (#1498).
echo
python3 scripts/version_mentions.py "$CURRENT_VERSION" >&2 ||
  echo "warning: scripts/version_mentions.py failed; look for $CURRENT_VERSION by hand (git grep)" >&2

echo
echo "Done. Review the diff, then run cargo fmt/clippy/test before committing."

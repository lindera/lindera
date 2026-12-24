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

# The expressions below are read by GNU sed and by the sed of macOS, so they
# keep to what both take: `;` before the `}` of a group, `\{1,\}` for one or
# more, and no `-i`, whose argument differs (#1674).
#
# edit_file <file> <sed argument>...
# Runs sed on the file and writes the result back into it. The file is written
# and not replaced, so it keeps its permissions.
edit_file() {
  local file="$1" tmp
  shift
  tmp="$(mktemp)"
  sed "$@" "$file" > "$tmp"
  cat "$tmp" > "$file"
  rm "$tmp"
}

# --- Cargo.toml: workspace.package.version + every internal lindera-* pin ---
edit_file Cargo.toml \
  -e "s/^version = \"$CURRENT_RE\"\$/version = \"$NEW_VERSION\"/" \
  -e "s/^\(lindera[a-z-]* = { version = \"\)$CURRENT_RE\(\"\)/\1$NEW_VERSION\2/"

# --- Cargo.lock: version field of every lindera-owned workspace member ---
# Path dependencies have no `source` line, so `version` always directly
# follows `name` for these entries.
edit_file Cargo.lock "/^name = \"lindera/{n;s/^version = \"$CURRENT_RE\"\$/version = \"$NEW_VERSION\"/;}"

# --- lindera-ruby/Cargo.toml: exact `=X.Y.Z` pins on lindera crates ---
# The gem compiles against crates.io at install time, so lindera-ruby pins the
# release it ships with instead of inheriting the workspace requirement.
edit_file lindera-ruby/Cargo.toml "s/^\(lindera[a-z-]* = { version = \"=\)$CURRENT_RE\(\"\)/\1$NEW_VERSION\2/"

# --- lindera-ruby/lindera.gemspec ---
# No `^` anchor: the assignment is indented inside the `Gem::Specification.new`
# block, not at the start of the line. Single quotes, which RuboCop
# (`make lint-lindera-ruby`) keeps the gemspec's string literals in.
edit_file lindera-ruby/lindera.gemspec "s/\(spec\.version = '\)$CURRENT_RE\('\)/\1$NEW_VERSION\2/"

# --- lindera-c: the version constants of the header ---
# cbindgen copies the constants of lindera-c/src/version.rs into
# lindera-c/include/lindera.h as literals, so both files have the three
# numbers. The build of lindera-c fails when the constants are not the
# version of the workspace, and the header check of the CI when the header
# is not what cbindgen makes of the sources.
IFS=. read -r NEW_MAJOR NEW_MINOR NEW_PATCH <<<"$NEW_VERSION"
edit_file lindera-c/src/version.rs \
  -e "s/^\(pub const LINDERA_VERSION_MAJOR: u32 = \)[0-9]*;\$/\1$NEW_MAJOR;/" \
  -e "s/^\(pub const LINDERA_VERSION_MINOR: u32 = \)[0-9]*;\$/\1$NEW_MINOR;/" \
  -e "s/^\(pub const LINDERA_VERSION_PATCH: u32 = \)[0-9]*;\$/\1$NEW_PATCH;/"
edit_file lindera-c/include/lindera.h \
  -e "s/^\(#define LINDERA_VERSION_MAJOR \)[0-9]*\$/\1$NEW_MAJOR/" \
  -e "s/^\(#define LINDERA_VERSION_MINOR \)[0-9]*\$/\1$NEW_MINOR/" \
  -e "s/^\(#define LINDERA_VERSION_PATCH \)[0-9]*\$/\1$NEW_PATCH/"

# --- lindera-go: the version of the module ---
# The module has the version of Lindera (its tag, lindera-go/v<version>, is
# made by release.yml), in two places: ModuleVersion, and the three numbers
# cgo compares the header of the C library with. A test of lindera-go fails
# when they disagree, or disagree with the path of go.mod.
edit_file lindera-go/version.go "s/^const ModuleVersion = \"$CURRENT_RE\"\$/const ModuleVersion = \"$NEW_VERSION\"/"
edit_file lindera-go/cgo.go \
  -e "s/^\(#define LINDERA_GO_VERSION_MAJOR \)[0-9]*\$/\1$NEW_MAJOR/" \
  -e "s/^\(#define LINDERA_GO_VERSION_MINOR \)[0-9]*\$/\1$NEW_MINOR/" \
  -e "s/^\(#define LINDERA_GO_VERSION_PATCH \)[0-9]*\$/\1$NEW_PATCH/"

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
    while IFS= read -r -d '' file; do
      edit_file "$file" -E "s#$GO_PATH_RE([^0-9.]|\$)#github.com/lindera/lindera/lindera-go/v$NEW_MAJOR\1#g"
    done
fi

# --- lindera-dotnet: the version of the package ---
# The package Lindera has the version of Lindera. A test of lindera-dotnet
# fails when it disagrees with the version of the library, and another when
# it disagrees with the version of the header.
edit_file lindera-dotnet/src/Lindera/Lindera.csproj "s#^\(    <Version>\)$CURRENT_RE\(</Version>\)\$#\1$NEW_VERSION\2#"

# --- lindera-java: the version of the jar ---
# The jar dev.lindera:lindera has the version of Lindera: the native library
# refuses to load with a Java library of another version, and the release of
# Maven Central checks it (scripts/pack_lindera_java.sh). Only the version of
# the project, which is indented by two spaces: those of the dependencies and
# the plugins are deeper.
edit_file lindera-java/pom.xml "s#^\(  <version>\)$CURRENT_RE\(</version>\)\$#\1$NEW_VERSION\2#"

# --- lindera-nodejs/index.js: NAPI-generated binding-version guard ---
# Regenerated by `napi build`, but a version bump alone changes nothing else
# in this file, so a literal substitution reproduces the same output.
edit_file lindera-nodejs/index.js "s/$CURRENT_RE/$NEW_VERSION/g"

# --- docs: sample `version()` output in the WASM tokenizer API guide ---
# Only the `console.log(version())` example line: the pages also mention
# past releases (e.g. which release's ko-dic ships no space-penalty rules),
# and those must not follow the version.
edit_file docs/src/lindera-wasm/tokenizer_api.md "/console\.log(version())/s/$CURRENT_RE/$NEW_VERSION/"
edit_file docs/ja/src/lindera-wasm/tokenizer_api.md "/console\.log(version())/s/$CURRENT_RE/$NEW_VERSION/"

# --- docs: output and examples whose only variable part is the version ---
# What a reader of the released version sees (#1497). Each `edit_file` picks its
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
  edit_file "$book/lindera-cli/commands.md" \
    -e "/^[a-z-]\{1,\} \{1,\}$CURRENT_RE \{1,\}ok /s/$CURRENT_RE/$NEW_VERSION/" \
    -e "/^Downloading https:/s/$CURRENT_RE/$NEW_VERSION/g"
  # The warnings of a build script, and the URL a build downloads from a mirror.
  edit_file "$book/getting_started/environment_variables.md" \
    -e "/^warning: lindera-[a-z-]*@$CURRENT_RE:/s/$CURRENT_RE/$NEW_VERSION/" \
    -e "/^https:\/\/mirror\.example\//s/$CURRENT_RE/$NEW_VERSION/g"
  # The example of the name of an archive and of the pin of a published crate.
  edit_file "$book/development/dictionary_release.md" "/lindera-ipadic-$CURRENT_RE\.zip/s/$CURRENT_RE/$NEW_VERSION/g"
done

# --- package.json files: edit structurally via jq (same idiom as the
# --- Makefile's own wasm-package-json version sync) to avoid formatting risk.
for pkg_json in lindera-nodejs/package.json lindera-wasm/example/package.json; do
  tmp="$(mktemp)"
  jq --arg v "$NEW_VERSION" '.version = $v' "$pkg_json" > "$tmp"
  cat "$tmp" > "$pkg_json"
  rm "$tmp"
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

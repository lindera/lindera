#!/usr/bin/env bash
#
# Tags the Go module lindera-go for a release: the tag lindera-go/v<version>
# on the commit of the release, pushed to the remote (#1540).
#
# Usage:
#   scripts/tag_lindera_go.sh <version> <commit> [<remote>]
#
# Example:
#   scripts/tag_lindera_go.sh 7.4.0 "$GITHUB_SHA"
#
# The go command finds the versions of a module in a subdirectory by the
# tags <subdirectory>/v<version>, and the module proxy keeps a version once
# it has served it: a tag that is moved or deleted afterwards does not
# change what users get, and makes the checksum database disagree with the
# repository. So the tag is made once, by the release workflow, after the
# release is public, and this script never moves one:
#
#   - when the remote has the tag on <commit>, it does nothing;
#   - when the remote has the tag on another commit, it fails;
#   - otherwise it makes the tag on <commit> and pushes it.
#
# <version> must be the version of the module (ModuleVersion in
# lindera-go/version.go), and <commit> a commit of this repository. <remote>
# is the remote to push to. Default: origin.

set -euo pipefail

if [ "$#" -lt 2 ] || [ "$#" -gt 3 ]; then
  echo "Usage: $(basename "$0") <version> <commit> [<remote>]" >&2
  exit 1
fi

version=$1
commit=$2
remote="${3:-origin}"

if ! [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "error: '$version' is not a version (expected X.Y.Z)" >&2
  exit 1
fi

cd "$(dirname "${BASH_SOURCE[0]}")/.."

module_version="$(sed -n 's/^const ModuleVersion = "\(.*\)"$/\1/p' lindera-go/version.go | tr -d '\r')"
if [ "$module_version" != "$version" ]; then
  echo "error: the version is $version, and lindera-go/version.go has $module_version" >&2
  exit 1
fi

# The full name of the commit: the remote names commits in full.
if ! commit="$(git rev-parse --verify --quiet "$commit^{commit}")"; then
  echo "error: $2 is no commit of this repository" >&2
  exit 1
fi

tag="lindera-go/v$version"

# The commit the remote has the tag on: the line of the peeled tag (^{}) for
# an annotated tag, the line of the tag itself for a lightweight one.
refs="$(git ls-remote "$remote" "refs/tags/$tag" "refs/tags/$tag^{}")"
existing="$(awk -v peeled="refs/tags/$tag^{}" '$2 == peeled { print $1 }' <<< "$refs")"
if [ -z "$existing" ]; then
  existing="$(awk -v ref="refs/tags/$tag" '$2 == ref { print $1 }' <<< "$refs")"
fi

if [ -n "$existing" ]; then
  if [ "$existing" = "$commit" ]; then
    echo "$tag is already on $commit"
    exit 0
  fi
  echo "error: $remote has $tag on $existing, and the release is $commit." >&2
  echo "       A tag of the Go module is never moved: the module proxy keeps the version it has served." >&2
  exit 1
fi

git tag "$tag" "$commit"
git push "$remote" "refs/tags/$tag"
echo "$tag is on $commit"

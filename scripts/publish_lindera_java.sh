#!/usr/bin/env bash
#
# Signs the release of lindera-java that scripts/pack_lindera_java.sh made,
# and uploads it to Maven Central through the API of the Central Portal
# (#1542). The files are those that were checked: nothing is built again.
#
# Usage:
#   scripts/publish_lindera_java.sh <repository dir> <version> <publishing type> [drop]
#
# <repository dir> holds dev/lindera/lindera/<version>/. <publishing type> is
# AUTOMATIC (a release: the Central Portal publishes the deployment once it
# is validated) or USER_MANAGED (a try: the deployment waits to be
# published). With `drop`, a deployment that was validated is dropped
# (removed without being published), which a try of the release workflow
# does.
#
# A version that Maven Central has already is not uploaded again, so that
# the job can run again.
#
# Environment:
#   MAVEN_CENTRAL_USERNAME, MAVEN_CENTRAL_PASSWORD  The user token of the
#                        Central Portal.
#   MAVEN_GPG_PASSPHRASE The passphrase of the key that signs, which gpg has
#                        (the workflow imports MAVEN_GPG_PRIVATE_KEY).
#   LINDERA_JAVA_CENTRAL The address of the Central Portal. Default:
#                        https://central.sonatype.com.
#
# Needs gpg, curl, jq and Python 3.

set -euo pipefail

if [ "$#" -lt 3 ] || [ "$#" -gt 4 ]; then
  echo "Usage: $(basename "$0") <repository dir> <version> <publishing type> [drop]" >&2
  exit 1
fi

repository=$1
version=$2
publishing=$3
drop=${4:-}
central="${LINDERA_JAVA_CENTRAL:-https://central.sonatype.com}"
case "$publishing" in AUTOMATIC | USER_MANAGED) ;; *)
  echo "error: the publishing type is $publishing, neither AUTOMATIC nor USER_MANAGED" >&2
  exit 1
  ;;
esac
case "$drop" in "" | drop) ;; *)
  echo "error: the fourth argument is $drop, not drop" >&2
  exit 1
  ;;
esac
for variable in MAVEN_CENTRAL_USERNAME MAVEN_CENTRAL_PASSWORD MAVEN_GPG_PASSPHRASE; do
  if [ -z "${!variable:-}" ]; then
    echo "error: $variable is not set" >&2
    exit 1
  fi
done

path="dev/lindera/lindera/$version"
if [ ! -d "$repository/$path" ]; then
  echo "error: there is no $path in $repository" >&2
  exit 1
fi

# A version that Maven Central serves is not uploaded again.
if curl -fsSI "https://repo1.maven.org/maven2/$path/lindera-$version.pom" > /dev/null 2>&1; then
  echo "--- Maven Central has dev.lindera:lindera:$version already: nothing is uploaded ---"
  exit 0
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/bundle/$path"
cp "$repository/$path"/lindera-"$version"* "$work/bundle/$path/"

# The signature and the checksums of each file, which Maven Central asks for.
for file in "$work/bundle/$path"/*; do
  gpg --batch --yes --pinentry-mode loopback --passphrase-fd 0 --armor --detach-sign \
    --output "$file.asc" "$file" <<< "$MAVEN_GPG_PASSPHRASE"
  gpg --batch --verify "$file.asc" "$file" 2> /dev/null
done
python3 - "$work/bundle/$path" "$work/bundle.zip" "$work/bundle" <<'PYTHON'
import hashlib
import pathlib
import sys
import zipfile

directory, archive, root = (pathlib.Path(a) for a in sys.argv[1:])
for file in sorted(directory.iterdir()):
    if file.suffix in {".asc", ".md5", ".sha1"}:
        continue
    data = file.read_bytes()
    pathlib.Path(f"{file}.md5").write_text(hashlib.md5(data).hexdigest())
    pathlib.Path(f"{file}.sha1").write_text(hashlib.sha1(data).hexdigest())
with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
    for file in sorted(directory.iterdir()):
        bundle.write(file, file.relative_to(root).as_posix())
        print(f"  {file.relative_to(root).as_posix()}")
PYTHON

# The token in a header file, so that it is in no command line.
token="$(printf '%s:%s' "$MAVEN_CENTRAL_USERNAME" "$MAVEN_CENTRAL_PASSWORD" | base64 | tr -d '\n')"
printf 'Authorization: Bearer %s\n' "$token" > "$work/header"
unset token

deployment="$(curl -fsS --retry 3 -X POST -H @"$work/header" \
  -F "bundle=@$work/bundle.zip" \
  "$central/api/v1/publisher/upload?name=lindera-$version&publishingType=$publishing")"
echo "--- uploaded: the deployment $deployment ($publishing) ---"

# The Central Portal validates the bundle, then publishes it (AUTOMATIC), or
# waits (USER_MANAGED). It is asked every 20 seconds, for half an hour.
state=""
for attempt in $(seq 1 90); do
  status="$(curl -fsS --retry 3 -X POST -H @"$work/header" \
    "$central/api/v1/publisher/status?id=$deployment")"
  state="$(jq -r '.deploymentState' <<< "$status")"
  echo "the deployment is $state (attempt $attempt)"
  case "$state" in
  FAILED)
    jq '.errors' <<< "$status"
    echo "error: the Central Portal did not validate the deployment $deployment" >&2
    exit 1
    ;;
  VALIDATED)
    [ "$publishing" = USER_MANAGED ] && break
    ;;
  PUBLISHING | PUBLISHED)
    break
    ;;
  esac
  sleep 20
done
case "$state" in
VALIDATED | PUBLISHING | PUBLISHED) ;;
*)
  echo "error: the deployment $deployment is still $state after half an hour" >&2
  exit 1
  ;;
esac

if [ "$drop" = drop ]; then
  curl -fsS --retry 3 -X DELETE -H @"$work/header" \
    "$central/api/v1/publisher/deployment/$deployment"
  echo "--- the deployment $deployment was validated, and dropped ---"
else
  echo "--- the deployment $deployment is $state ---"
fi

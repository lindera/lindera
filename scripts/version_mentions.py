#!/usr/bin/env python3
"""Lists the tracked files that still mention a version of Lindera.

`scripts/bump-up-version.sh` calls it after a bump, with the version it left,
to show what it did not rewrite: a line that should follow the version and
that the script does not know yet is in this list.

A mention is listed only when it is the version: not when a digit, or a
period with a digit, goes on before or after it (`127.0.0.1` for `7.0.0`),
and not on the line of a `Cargo.toml` that sets something else than the
version of a crate of Lindera (`dirs = "7.0.0"`).

The list has two parts. The first has the mentions in the code blocks of
Markdown files, in manifests and in sources, where a line that should follow
the version can be. The second has the mentions in the sentences of Markdown
files, which as a rule say what a version did ("from that version on") and
stay. A line is listed once, however often it names the version.

Usage:
    python3 scripts/version_mentions.py <version>

It reads the files `git grep` finds from the directory it is run in, without
`Cargo.lock`, the changelogs, `scripts/bump-up-version.sh` and itself, prints
the list, and exits with 0 whatever it found.
"""

import re
import subprocess
import sys
from pathlib import PurePosixPath

# What `git grep` leaves out: the lock file, which the bump rewrites and which
# holds the versions of every dependency; the changelogs, which keep the old
# versions as history; and the examples of the bump script and of this one.
EXCLUDED = [
    ":(exclude)Cargo.lock",
    ":(exclude,glob)**/CHANGES.md",
    ":(exclude,glob)**/CHANGELOG.md",
    ":(exclude)scripts/bump-up-version.sh",
    ":(exclude)scripts/version_mentions.py",
]

# The characters shown before and after a mention.
BEFORE = 60
AFTER = 40

# A line of a manifest that sets a key: `dirs = "7.0.0"`, `lindera = { ... }`.
MANIFEST_KEY = re.compile(r"^\s*([A-Za-z0-9_-]+)\s*=")


def version_pattern(version):
    """Returns the pattern of `version` where it is not a part of a longer number."""
    return re.compile(r"(?<![0-9.])" + re.escape(version) + r"(?!\.?[0-9])")


def files_with(version):
    """Returns the tracked files that hold the text of `version`."""
    result = subprocess.run(
        ["git", "grep", "-l", "-z", "--fixed-strings", version, "--", ".", *EXCLUDED],
        capture_output=True,
        check=False,
    )
    # `git grep` exits with 1 when nothing matches.
    if result.returncode not in (0, 1):
        sys.exit(result.stderr.decode("utf-8", errors="replace"))
    return [name for name in result.stdout.decode("utf-8").split("\0") if name]


def of_another_crate(path, line):
    """Tells whether a line of a `Cargo.toml` sets something else than a version of Lindera."""
    if PurePosixPath(path).name != "Cargo.toml":
        return False
    key = MANIFEST_KEY.match(line)
    return (
        bool(key)
        and key.group(1) != "version"
        and not key.group(1).startswith("lindera")
    )


def excerpt(line, start, end):
    """Returns the text of `line` around the mentions in `start..end`, on one line."""
    left = max(0, start - BEFORE)
    right = min(len(line), end + AFTER)
    text = " ".join(line[left:right].split())
    return ("…" if left > 0 else "") + text + ("…" if right < len(line) else "")


def mentions(path, pattern):
    """Yields (line number, excerpt, in a sentence) for each line of a file with a mention.

    The excerpt goes from the first mention of the line to its last. A line
    is in a sentence when the file is Markdown and the line is outside a
    fenced code block.
    """
    with open(path, "rb") as file:
        data = file.read()
    if b"\0" in data:
        return
    markdown = path.endswith(".md")
    in_code_block = False
    for number, line in enumerate(
        data.decode("utf-8", errors="replace").splitlines(), start=1
    ):
        if markdown and line.lstrip().startswith(("```", "~~~")):
            in_code_block = not in_code_block
            continue
        if of_another_crate(path, line):
            continue
        found = list(pattern.finditer(line))
        if found:
            yield (
                number,
                excerpt(line, found[0].start(), found[-1].end()),
                markdown and not in_code_block,
            )


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    version = sys.argv[1]
    pattern = version_pattern(version)
    code, sentences = [], []
    files = set()
    for path in sorted(files_with(version)):
        for number, text, in_sentence in mentions(path, pattern):
            (sentences if in_sentence else code).append(f"  {path}:{number}: {text}")
            files.add(path)
    if not files:
        print(f"No tracked file mentions {version} any more.")
        return
    total = len(code) + len(sentences)
    print(
        f"warning: {version} is still mentioned on {total} lines of {len(files)} files that this script did not update."
    )
    print()
    print(
        f"In code blocks, manifests and sources ({len(code)}). A line that should follow the version is here:"
    )
    print("\n".join(code) if code else "  (none)")
    print()
    print(
        f"In the sentences of Markdown files ({len(sentences)}). As a rule these say what a version did, and stay:"
    )
    print("\n".join(sentences) if sentences else "  (none)")
    print()
    print(
        "Extend scripts/bump-up-version.sh for a line that should follow the version."
    )


if __name__ == "__main__":
    main()

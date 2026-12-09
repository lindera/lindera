#!/usr/bin/env python3
"""The text of each category of the chapter on text mining, one file a category.

    python3 -I -B make_lines.py <articles directory> <out directory>

The articles directory is the one ../search/wikinews/fetch_wikinews.py writes:
a directory a category, a file an article, its title on the first line. For
each category, writes `<category>.txt` with the lines of the bodies of its
articles in the order of their files, without the empty lines and the lines of
headings (`== 出典 ==`). count_pairs.py and pair_methods.py read these files.
"""

import sys
from pathlib import Path

source, out = Path(sys.argv[1]), Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
for directory in sorted(path for path in source.iterdir() if path.is_dir()):
    lines = []
    for path in sorted(directory.glob("*.txt")):
        _, _, body = path.read_text(encoding="utf-8").partition("\n")
        lines += [
            line
            for line in body.splitlines()
            if line.strip() and not (line.startswith("==") and line.endswith("=="))
        ]
    text = "".join(f"{line}\n" for line in lines)
    (out / f"{directory.name}.txt").write_text(text, encoding="utf-8")
    print(
        f"{directory.name}: articles {len(list(directory.glob('*.txt')))}, lines {len(lines)}"
    )

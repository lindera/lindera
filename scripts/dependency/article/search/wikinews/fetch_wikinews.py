#!/usr/bin/env python3
"""Fetch the plain text of the articles of the Japanese Wikinews that the article counts on.

    python3 -I -B fetch_wikinews.py <out directory>

The articles are those of titles/<category>.txt: 300 of each of six
categories, chosen at random (seed 1205) among the members of the category on
2026-12-05. A category gets more members with time, so the titles are kept
here rather than chosen again. Writes <out directory>/<category in Japanese>/
with titles.list and one <n>.txt per article (the first line is the title),
as the scripts of this directory read them; an article that is there already
is not fetched again. The text is the plain extract of the current revision:
an article edited since 2026-12-05 differs from the one the article counted.

The Japanese Wikinews is under CC BY 4.0 (https://ja.wikinews.org/).
"""

import json
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

CATEGORIES = {
    "sports": "スポーツ",
    "incidents": "事件",
    "politics": "政治",
    "economy": "経済",
    "weather": "気象",
    "obituaries": "訃報",
}
API = "https://ja.wikinews.org/w/api.php"


def get(parameters):
    url = API + "?" + urllib.parse.urlencode({**parameters, "format": "json"})
    request = urllib.request.Request(
        url, headers={"User-Agent": "lindera-article-scripts"}
    )
    for attempt in range(6):
        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                return json.load(response)
        except urllib.error.HTTPError as error:
            if error.code != 429 or attempt == 5:
                raise
            time.sleep(20 * (attempt + 1))
    raise RuntimeError("unreachable")


out = Path(sys.argv[1])
here = Path(__file__).parent
for name, category in CATEGORIES.items():
    titles = (here / "titles" / f"{name}.txt").read_text(encoding="utf-8").splitlines()
    directory = out / category
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "titles.list").write_text("\n".join(titles) + "\n", encoding="utf-8")
    characters = fetched = 0
    for number, title in enumerate(titles):
        path = directory / f"{number:03d}.txt"
        if not path.exists():
            pages = get(
                {
                    "action": "query",
                    "prop": "extracts",
                    "explaintext": "1",
                    "titles": title,
                }
            )["query"]["pages"]
            text = next(iter(pages.values())).get("extract", "")
            path.write_text(title + "\n" + text + "\n", encoding="utf-8")
            fetched += 1
            time.sleep(1)
        characters += len(path.read_text(encoding="utf-8"))
    print(
        f"{category}: articles {len(titles)}, fetched {fetched}, characters {characters}"
    )

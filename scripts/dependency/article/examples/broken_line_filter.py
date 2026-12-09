#!/usr/bin/env python3
"""The token filter japanese_dependency on a text with a newline in a sentence.

    python -I -B broken_line_filter.py <dictionary> <model>

Prints, for a sentence on one line and for the same sentence broken by a
newline, each bunsetsu with the number of its sentence and what it depends on:
unlike the command, the filter does not end a sentence at a newline between
two words.
"""

import sys
from collections import defaultdict

from lindera import TokenizerBuilder

dictionary, model = sys.argv[1:3]
tokenizer = (
    TokenizerBuilder()
    .set_dictionary(dictionary)
    .append_token_filter("japanese_dependency", {"model": model})
    .build()
)

for text in [
    "太郎は花子が読んでいる本を母に渡した。",
    "太郎は花子が読んでいる\n本を母に渡した。",
    "太郎は花子が読ん\nでいる本を母に渡した。",
]:
    print(repr(text))
    bunsetsu = defaultdict(lambda: {"text": "", "head": None})
    for token in tokenizer.tokenize(text):
        dependency = token.dependency
        one = bunsetsu[(dependency.sentence, dependency.bunsetsu)]
        one["text"] += token.surface
        one["head"] = dependency.head
    for (sentence, number), one in bunsetsu.items():
        target = (
            ""
            if one["head"] is None
            else " -> " + repr(bunsetsu[(sentence, one["head"])]["text"])
        )
        print(f"  {sentence}-{number} {one['text']!r}{target}")

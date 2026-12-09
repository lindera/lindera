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

text = "太郎は花子が読んでいる本を母に渡した。母は喜んだ。"

# 文と文節の番号ごとに、表層と係り先をまとめる
bunsetsu = defaultdict(lambda: {"text": "", "head": None})
for token in tokenizer.tokenize(text):
    dependency = token.dependency
    one = bunsetsu[(dependency.sentence, dependency.bunsetsu)]
    one["text"] += token.surface
    one["head"] = dependency.head

for (sentence, number), one in bunsetsu.items():
    if one["head"] is None:
        print(f"{sentence}-{number} {one['text']}")
    else:
        target = bunsetsu[(sentence, one["head"])]["text"]
        print(f"{sentence}-{number} {one['text']} -> {target}")

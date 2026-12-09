import sys
from collections import Counter

from lindera import TokenizerBuilder

tokenizer = (
    TokenizerBuilder()
    .set_dictionary(sys.argv[1])
    .append_token_filter("japanese_dependency", {"model": sys.argv[2]})
    .build()
)

count = Counter()
for line in sys.stdin:
    # 文と文節の番号ごとに、名詞、助詞、述語をまとめる
    chunks = {}
    for token in tokenizer.tokenize(line.strip()):
        dep, pos, kind = token.dependency, token.details[0], token.details[1]
        base = token.details[6] if len(token.details) > 6 else "*"
        base = token.surface if base == "*" else base
        chunk = chunks.setdefault(
            (dep.sentence, dep.bunsetsu),
            {
                "noun": "",
                "particle": None,
                "word": None,
                "verb": False,
                "passive": False,
                "head": dep.head,
            },
        )
        if pos == "名詞" and dep.role != "function":
            chunk["noun"] += token.surface
        if pos == "動詞":
            chunk["verb"] = True
        if dep.role in ("head", "head_function"):
            chunk["word"] = base
        elif dep.role == "function" and kind == "格助詞":
            chunk["particle"] = token.surface
        if pos == "動詞" and kind == "接尾":
            chunk["passive"] = base in ("れる", "られる")
    # 名詞の文節が「が」か「を」で動詞の文節に係る組を数える
    for (sentence, _), chunk in chunks.items():
        target = chunks.get((sentence, chunk["head"]))
        if (
            chunk["noun"]
            and chunk["particle"] in ("が", "を")
            and target
            and target["verb"]
        ):
            word = target["word"] + ("(される)" if target["passive"] else "")
            count[(chunk["noun"], chunk["particle"], word)] += 1

for (noun, particle, word), n in count.most_common():
    print(f"{n} {noun}{particle} → {word}")

#!/usr/bin/env python3
"""Lindera and GiNZA on the same sentences, counted by character positions.

    python3 -I -B ginza_compare.py texts <conllu>
    python3 -I -B ginza_compare.py lindera <conllu> <output of `lindera dependency parse --line-as-sentence`>
    <ginza venv>/bin/python -I -B ginza_compare.py mcnemar <conllu> <output of lindera> <model name>
    <ginza venv>/bin/python -I -B ginza_compare.py ginza <conllu> <model name> [<repeats for the speed> [<components to leave out, with commas>]]

The answer is made from the CoNLL-U file as `lindera dependency convert`
makes it (lindera-dependency/src/corpus/convert.rs): a word with
`BunsetuBILabel=B` starts a bunsetsu, the word whose head is outside a
bunsetsu gives its head, and coordination is put back in the form of the
Kyoto corpus. The sentences that are not a tree the parsers assume are left
out, as Lindera leaves them out. Unlike `convert`, the bunsetsu are not
projected on the morphemes of a dictionary: a bunsetsu is its span of
characters, spaces not counted, so that tools with different words are
compared with the same answer.

The output of GiNZA is a UD tree with its own bunsetsu (`ginza.bunsetu_spans`),
and goes through the same steps. A text is given to GiNZA as one sentence.

Counted as `lindera dependency evaluate` counts: the F of the bunsetsu (same
span), and, over the bunsetsu of the answer but the last of each sentence,
those for which the output has a bunsetsu of the same span whose head has the
span of the head in the answer.

`mcnemar` pairs the two outputs arc by arc, over those bunsetsu of the answer,
and prints the exact two-sided p of McNemar's test, as `lindera dependency
evaluate --compare` does.
"""

import sys
import time


def restore_coordination(heads, conjunct):
    """convert.rs, restore_coordination: `a → h, b → a, c → a` becomes `a → b, b → c, c → h`."""
    count = len(heads)
    conjuncts = [[] for _ in range(count)]
    for index in range(count):
        if conjunct[index] and heads[index] is not None:
            conjuncts[heads[index]].append(index)
    new_heads = list(heads)
    seen = [False] * count
    stack = [
        (index, heads[index]) for index in reversed(range(count)) if not conjunct[index]
    ]
    while stack:
        index, target = stack.pop()
        if seen[index]:
            continue
        seen[index] = True
        chain = conjuncts[index]
        if not chain:
            new_heads[index] = target
            continue
        new_heads[index] = chain[0]
        for position, one in enumerate(chain):
            stack.append(
                (one, chain[position + 1] if position + 1 < len(chain) else target)
            )
    return new_heads


def is_tree(heads):
    """One root, the last bunsetsu; every other head to the right; no crossing arcs."""
    count = len(heads)
    if [index for index, head in enumerate(heads) if head is None] != [count - 1]:
        return False
    if any(head is not None and head <= index for index, head in enumerate(heads)):
        return False
    for i in range(count - 1):
        for j in range(i + 1, heads[i]):
            if heads[j] is not None and heads[j] > heads[i]:
                return False
    return True


def to_bunsetsu(words):
    """words: (characters without spaces, head index or None, is a conjunct, starts a bunsetsu).

    Returns the spans of the bunsetsu in characters and their heads, or None
    when a bunsetsu has no word that leaves it.
    """
    spans, of, position = [], [], 0
    for form, _, _, starts in words:
        if starts or not spans:
            spans.append([position, position])
        position += len(form)
        spans[-1][1] = position
        of.append(len(spans) - 1)
    heads, conjunct, found = (
        [None] * len(spans),
        [False] * len(spans),
        [False] * len(spans),
    )
    for index, (_, head, conj, _) in enumerate(words):
        target = None if head is None else of[head]
        if target == of[index]:
            continue
        heads[of[index]], conjunct[of[index]], found[of[index]] = (
            target,
            target is not None and conj,
            True,
        )
    if not all(found):
        return None
    return [tuple(span) for span in spans], restore_coordination(heads, conjunct)


def read_conllu(path):
    """Every sentence: its text, and its bunsetsu (None when they cannot be made)."""
    sentences, words, text = [], [], None
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            line = line.rstrip("\n")
            if line.startswith("# text = "):
                text = line[9:]
            elif not line:
                if words:
                    sentences.append((text, to_bunsetsu(words)))
                words, text = [], None
            elif not line.startswith("#"):
                columns = line.split("\t")
                if "-" in columns[0] or "." in columns[0]:
                    continue
                head = int(columns[6])
                words.append(
                    (
                        columns[1].replace(" ", ""),
                        None if head == 0 else head - 1,
                        columns[7] == "conj",
                        "BunsetuBILabel=B" in columns[9],
                    )
                )
    if words:
        sentences.append((text, to_bunsetsu(words)))
    return sentences


def read_lattice(path):
    """The sentences of a file in the lattice format: spans in characters, and heads."""
    sentences, spans, heads, position = [], [], [], 0
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            line = line.rstrip("\n")
            if line == "EOS":
                sentences.append((spans, heads))
                spans, heads, position = [], [], 0
            elif (
                line.startswith("* ")
                and len(line.split(" ")) >= 3
                and line.split(" ")[1].isdigit()
            ):
                head = int(line.split(" ")[2][:-1])
                heads.append(None if head < 0 else head)
                spans.append([position, position])
            else:
                position += len(line.split("\t")[0].replace(" ", ""))
                spans[-1][1] = position
    return [([tuple(span) for span in spans], heads) for spans, heads in sentences]


def evaluate(label, gold, system):
    """gold, system: aligned lists of (spans, heads), a gold of None being left out."""
    kept = arcs = right = gold_chunks = system_chunks = same_chunks = 0
    flags = []
    for answer, output in zip(gold, system, strict=True):
        if answer is None or not is_tree(answer[1]):
            continue
        kept += 1
        spans, heads = answer
        out_spans, out_heads = output
        if spans[-1][1] != out_spans[-1][1]:
            raise SystemExit(
                f"{label}: the characters differ in sentence {kept}: {spans[-1]} {out_spans[-1]}"
            )
        index_of = {span: index for index, span in enumerate(out_spans)}
        gold_chunks += len(spans)
        system_chunks += len(out_spans)
        same_chunks += sum(span in index_of for span in spans)
        for index, span in enumerate(spans[:-1]):
            arcs += 1
            good = False
            if span in index_of:
                head = out_heads[index_of[span]]
                good = head is not None and out_spans[head] == spans[heads[index]]
            right += good
            flags.append(good)
    precision, recall = same_chunks / system_chunks, same_chunks / gold_chunks
    f = 2 * precision * recall / (precision + recall)
    print(
        f"{label}: sentences {kept} of {len(gold)}, end to end {right}/{arcs} = {100 * right / arcs:.2f}%, chunking F {100 * f:.2f} ({same_chunks}/{system_chunks}, {same_chunks}/{gold_chunks})"
    )
    return flags


def mcnemar(one, other):
    """The arcs only one output has right, and the exact two-sided p."""
    from math import comb

    b = sum(x and not y for x, y in zip(one, other, strict=True))
    c = sum(y and not x for x, y in zip(one, other, strict=True))
    n, k = b + c, min(b, c)
    p = min(1.0, 2 * sum(comb(n, i) for i in range(k + 1)) / 2**n) if n else 1.0
    return b, c, p


def ginza_outputs(texts, model, repeats, exclude=()):
    import ginza
    import spacy
    from spacy.language import Language

    @Language.component("one_sentence")
    def one_sentence(doc):
        for token in doc[1:]:
            token.is_sent_start = False
        return doc

    nlp = spacy.load(model, exclude=list(exclude))
    before = "parser" if "parser" in nlp.pipe_names else None
    nlp.add_pipe("one_sentence", before=before)
    outputs, roots = [], 0
    for doc in nlp.pipe(texts):
        words, start_of = [], {span.start for span in ginza.bunsetu_spans(doc)}
        for token in doc:
            head = None if token.head.i == token.i else token.head.i
            words.append(
                (
                    token.orth_.replace(" ", ""),
                    head,
                    token.dep_ == "conj",
                    token.i in start_of,
                )
            )
        made = to_bunsetsu(words)
        if made is None:
            raise SystemExit(
                f"a bunsetsu of GiNZA has no word that leaves it: {doc.text}"
            )
        roots += sum(head is None for head in made[1]) > 1
        outputs.append(made)
    print(
        f"{model}: pipeline {nlp.pipe_names}, texts with more than one root: {roots} of {len(texts)}"
    )
    best = None
    for _ in range(repeats):
        started = time.perf_counter()
        for _ in nlp.pipe(texts):
            pass
        elapsed = time.perf_counter() - started
        best = elapsed if best is None else min(best, elapsed)
    if best is not None:
        print(
            f"{model}: {len(texts)} texts, best of {repeats}: {best:.2f} s, {len(texts) / best:.0f} texts per second"
        )
    return outputs


def main() -> None:
    command, conllu = sys.argv[1:3]
    sentences = read_conllu(conllu)
    if command == "texts":
        for text, _ in sentences:
            print(text)
        return
    gold = [bunsetsu for _, bunsetsu in sentences]
    if command == "lindera":
        evaluate("lindera", gold, read_lattice(sys.argv[3]))
    elif command == "mcnemar":
        lindera = evaluate("lindera", gold, read_lattice(sys.argv[3]))
        other = evaluate(
            sys.argv[4],
            gold,
            ginza_outputs([text for text, _ in sentences], sys.argv[4], 0),
        )
        b, c, p = mcnemar(lindera, other)
        print(
            f"only lindera right: {b}, only {sys.argv[4]} right: {c}, both or neither: {len(lindera) - b - c}, McNemar exact p = {p:.3g}"
        )
    elif command == "ginza":
        repeats = int(sys.argv[4]) if len(sys.argv) > 4 else 0
        exclude = sys.argv[5].split(",") if len(sys.argv) > 5 else ()
        evaluate(
            sys.argv[3],
            gold,
            ginza_outputs(
                [text for text, _ in sentences], sys.argv[3], repeats, exclude
            ),
        )
    else:
        raise SystemExit(f"unknown command: {command}")


main()

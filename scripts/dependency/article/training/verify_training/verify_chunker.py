#!/usr/bin/env python3
"""The training of the chunker in the article: its formulas, computed with code of its own.

    python -I -B verify_chunker.py <dump directory> <stderr of verify-training> [<iterations of the second optimizer>]

`verify-training` (src/main.rs) trains the chunker with the released
lindera-dependency of Cargo.toml and writes the texts it trains on, with their feature strings, and the
weights it learned. From those alone, this computes what the article says:

1. the score s(x, y), the probability P(y | x) and the objective L(w, u), by
   a forward algorithm written here, against the last cost the optimizer of
   Lindera logged;
2. the forward algorithm and the best labels against a count of every
   sequence of labels, on the short texts, and the labels the model gives
   against the best labels;
3. the gradient of the article (the expected counts less the counts of the
   answer) against the slope of L measured by moving one weight;
4. how far the weights of Lindera are from the condition of a minimum;
5. the minimum another optimizer finds for the same L(w, u) (L-BFGS-B of
   SciPy on the weights split into their positive and negative parts), from
   the weights of Lindera and from weights of 0, against the cost of Lindera.
"""

import itertools
import math
import re
import sys
import time
from pathlib import Path

import numpy as np
from scipy import sparse
from scipy.optimize import minimize

dump = Path(sys.argv[1])
log = Path(sys.argv[2])
iterations = int(sys.argv[3]) if len(sys.argv) > 3 else 0
COEFFICIENT = 0.5  # lambda of the article
failed = 0


def report(name, ok, detail=""):
    global failed
    failed += not ok
    print(
        ("OK    " if ok else "FAIL  ") + name + (f": {detail}" if detail else ""),
        flush=True,
    )


def note(text):
    print("      " + text, flush=True)


# The weights Lindera learned.
names, rows = {}, []
with open(dump / "chunker_weights.tsv", encoding="utf-8") as lines:
    for line in lines:
        name, begin, inside = line.rstrip("\n").split("\t")
        names[name] = len(rows)
        rows.append((float(begin), float(inside)))
learned = np.array(rows)  # [feature string][label], B then I
count = len(names)
learned_transitions = np.zeros((3, 3))  # [from][to]: 0 the start or the end, 1 B, 2 I
with open(dump / "chunker_transitions.tsv", encoding="utf-8") as lines:
    for line in lines:
        source, target, weight = line.split("\t")
        learned_transitions[int(source), int(target)] = float(weight)

# The texts: one row of the matrix for each word, with its feature strings.
lengths, gold_list, predicted_list, pointer, indices = [], [], [], [0], []
length = 0
with open(dump / "chunker_texts.tsv", encoding="utf-8") as lines:
    for line in lines:
        line = line.rstrip("\n")
        if not line:
            if length:
                lengths.append(length)
            length = 0
            continue
        fields = line.split("\t")
        gold_list.append(0 if fields[0] == "B" else 1)
        predicted_list.append(0 if fields[1] == "B" else 1)
        indices.extend(names[name] for name in fields[2:])
        pointer.append(len(indices))
        length += 1
if length:
    lengths.append(length)
lengths = np.array(lengths)
texts, words, longest = len(lengths), len(gold_list), int(lengths.max())
features = sparse.csr_matrix(
    (
        np.ones(len(indices)),
        np.array(indices, dtype=np.int32),
        np.array(pointer, dtype=np.int64),
    ),
    shape=(words, count),
)
features_transposed = features.T.tocsr()
del indices
first = np.concatenate([[0], np.cumsum(lengths)[:-1]])
place = np.full(
    (texts, longest), -1, dtype=np.int64
)  # the row of the word of a text at a position
for position in range(longest):
    there = lengths > position
    place[there, position] = first[there] + position
active = place >= 0
gold = np.array(gold_list)
predicted = np.array(predicted_list)
note(
    f"texts {texts}, words {words}, longest text {longest} words, feature strings {count}, strings on the words {features.nnz}"
)
note(
    f"feature strings with a weight that is not 0: {(learned != 0).any(axis=1).sum()}; weights that are not 0: {(learned != 0).sum() + (learned_transitions != 0).sum()}"
)


def padded(values):
    """The values of the words (words x 2), as texts x positions x 2."""
    out = np.zeros((texts, longest, 2))
    out[active] = values[place[active]]
    return out


def path_scores(unigram, transitions, labels):
    """s(x, y) of each text for the labels of its words."""
    start, end, step = transitions[0, 1:], transitions[1:, 0], transitions[1:, 1:]
    on_words = unigram[np.arange(words), labels]
    total = np.bincount(
        np.repeat(np.arange(texts), lengths), weights=on_words, minlength=texts
    )
    label_of = np.zeros((texts, longest), dtype=np.int64)
    label_of[active] = labels[place[active]]
    total += start[label_of[:, 0]]
    total += end[label_of[np.arange(texts), lengths - 1]]
    for position in range(1, longest):
        there = active[:, position]
        total[there] += step[label_of[there, position - 1], label_of[there, position]]
    return total


def evaluate(weights, transitions, with_gradient=True, best=False):
    """The first term of L(w, u) and its gradient; with `best`, the best score of each text."""
    start, end, step = transitions[0, 1:], transitions[1:, 0], transitions[1:, 1:]
    unigram = np.column_stack([features @ weights[:, 0], features @ weights[:, 1]])
    table = padded(unigram)
    join = np.maximum if best else np.logaddexp
    alpha = np.empty((longest, texts, 2))
    alpha[0, :, 0] = table[:, 0, 0] + start[0]  # the first word is always B
    alpha[0, :, 1] = -np.inf
    for position in range(1, longest):
        before = alpha[position - 1]
        for label in (0, 1):
            alpha[position, :, label] = table[:, position, label] + join(
                before[:, 0] + step[0, label], before[:, 1] + step[1, label]
            )
    last = alpha[lengths - 1, np.arange(texts)]
    log_z = join(last[:, 0] + end[0], last[:, 1] + end[1])
    if best:
        return log_z
    loss = float((log_z - path_scores(unigram, transitions, gold)).sum())
    if not with_gradient:
        return loss
    beta = np.empty((longest, texts, 2))
    for position in range(longest - 1, -1, -1):
        if position + 1 < longest:
            after = beta[position + 1]
            for label in (0, 1):
                beta[position, :, label] = np.logaddexp(
                    step[label, 0] + table[:, position + 1, 0] + after[:, 0],
                    step[label, 1] + table[:, position + 1, 1] + after[:, 1],
                )
        ends_here = lengths - 1 == position
        beta[position, ends_here] = end
    marginal = np.zeros((words, 2))
    expected = np.zeros((3, 3))
    expected[0, 1] = texts
    for position in range(longest):
        there = active[:, position]
        here = np.exp(
            alpha[position, there] + beta[position, there] - log_z[there, None]
        )
        marginal[place[there, position]] = here
        if position:
            for a in (0, 1):
                for b in (0, 1):
                    expected[a + 1, b + 1] += np.exp(
                        alpha[position - 1, there, a]
                        + step[a, b]
                        + table[there, position, b]
                        + beta[position, there, b]
                        - log_z[there]
                    ).sum()
    ends = marginal[first + lengths - 1]
    expected[1, 0], expected[2, 0] = ends[:, 0].sum(), ends[:, 1].sum()
    answer = np.zeros((words, 2))
    answer[np.arange(words), gold] = 1.0
    gradient = np.column_stack(
        [
            features_transposed @ (marginal[:, 0] - answer[:, 0]),
            features_transposed @ (marginal[:, 1] - answer[:, 1]),
        ]
    )
    observed = np.zeros((3, 3))
    observed[0, 1] = texts
    label_of = np.zeros((texts, longest), dtype=np.int64)
    label_of[active] = gold[place[active]]
    np.add.at(observed, (label_of[np.arange(texts), lengths - 1] + 1, 0), 1.0)
    for position in range(1, longest):
        there = active[:, position]
        np.add.at(
            observed,
            (label_of[there, position - 1] + 1, label_of[there, position] + 1),
            1.0,
        )
    return loss, gradient, expected - observed


def penalty(weights, transitions):
    return COEFFICIENT * (np.abs(weights).sum() + np.abs(transitions).sum())


# 1. The objective.
began = time.time()
loss, gradient, gradient_transitions = evaluate(learned, learned_transitions)
total = loss + penalty(learned, learned_transitions)
logged = float(
    re.findall(r"best_cost: ([0-9.eE+-]+)", log.read_text(encoding="utf-8"))[-1]
)
note(f"one evaluation of L and its gradient: {time.time() - began:.1f} s")
note(
    f"first term (the sum of -log P): {loss:.9f}; second term (lambda times the sum of |w| and |u|): {penalty(learned, learned_transitions):.9f}"
)
report(
    "1. L(w, u) of the article is the cost the optimizer of Lindera logged",
    abs(total - logged) < 1e-9 * logged,
    f"computed here {total:.9f}, logged {logged:.9f}, difference {total - logged:.1e}",
)

# 2. The forward algorithm and the best labels, against every sequence of labels.
start, end, step = (
    learned_transitions[0, 1:],
    learned_transitions[1:, 0],
    learned_transitions[1:, 1:],
)
unigram = np.column_stack([features @ learned[:, 0], features @ learned[:, 1]])
best_scores = evaluate(learned, learned_transitions, best=True)
table = padded(unigram)
alpha_check = None
worst_count = worst_best = 0.0
counted = 0
log_z_all = None


def log_z_of_texts():
    alpha = np.empty((longest, texts, 2))
    alpha[0, :, 0] = table[:, 0, 0] + start[0]
    alpha[0, :, 1] = -np.inf
    for position in range(1, longest):
        before = alpha[position - 1]
        for label in (0, 1):
            alpha[position, :, label] = table[:, position, label] + np.logaddexp(
                before[:, 0] + step[0, label], before[:, 1] + step[1, label]
            )
    last = alpha[lengths - 1, np.arange(texts)]
    return np.logaddexp(last[:, 0] + end[0], last[:, 1] + end[1])


log_z_all = log_z_of_texts()
for text in np.flatnonzero(lengths <= 12):
    size = int(lengths[text])
    own = unigram[first[text] : first[text] + size]
    scores = []
    for rest in itertools.product((0, 1), repeat=size - 1):
        labels = (0, *rest)
        score = (
            start[labels[0]]
            + end[labels[-1]]
            + sum(own[position][label] for position, label in enumerate(labels))
        )
        score += sum(
            step[labels[position - 1]][labels[position]] for position in range(1, size)
        )
        scores.append(score)
    highest = max(scores)
    by_count = highest + math.log(sum(math.exp(score - highest) for score in scores))
    worst_count = max(worst_count, abs(by_count - log_z_all[text]))
    worst_best = max(worst_best, abs(highest - best_scores[text]))
    counted += 1
report(
    "2. the forward algorithm gives the sum over every sequence of labels",
    worst_count < 1e-9,
    f"{counted} texts of 12 words or fewer, largest difference of log Z {worst_count:.1e}",
)
report(
    "2. the best score is the best of every sequence of labels",
    worst_best < 1e-9,
    f"{counted} texts, largest difference {worst_best:.1e}",
)
of_model = path_scores(unigram, learned_transitions, predicted)
report(
    "2. the labels the model gives have the best score",
    np.abs(of_model - best_scores).max() < 1e-9,
    f"{texts} texts, largest difference {np.abs(of_model - best_scores).max():.1e}; the labels are the answer in {int(np.sum(np.add.reduceat((predicted == gold).astype(int), first) == lengths))} texts",
)

# 3. The gradient of the article against a measured slope.
step_size = 1e-5
moving = learned != 0
residual = np.abs(gradient + COEFFICIENT * np.sign(learned))
chosen = []
order = np.argsort(-np.where(moving, residual, 0.0), axis=None)[:3]
chosen += [
    (
        "the largest distance from the condition, weight not 0",
        *np.unravel_index(index, learned.shape),
    )
    for index in order
]
order = np.argsort(-np.where(moving, 0.0, np.abs(gradient)), axis=None)[:2]
chosen += [
    ("the largest gradient, weight 0", *np.unravel_index(index, learned.shape))
    for index in order
]
random = np.random.default_rng(0)
some = np.flatnonzero(moving.ravel())
chosen += [
    ("a weight that is not 0, at random", *np.unravel_index(index, learned.shape))
    for index in random.choice(some, 3, replace=False)
]
worst = 0.0
for what, feature, label in chosen:
    slopes = []
    for sign in (1, -1):
        moved = learned.copy()
        moved[feature, label] += sign * step_size
        slopes.append(evaluate(moved, learned_transitions, with_gradient=False))
    measured = (slopes[0] - slopes[1]) / (2 * step_size)
    worst = max(worst, abs(measured - gradient[feature, label]))
    note(
        f"{what}: w = {learned[feature, label]:+.5f}, gradient of the article {gradient[feature, label]:+.6f}, measured slope {measured:+.6f}"
    )
for source, target in [(1, 0), (1, 1), (1, 2), (2, 0), (2, 1), (2, 2)]:
    slopes = []
    for sign in (1, -1):
        moved = learned_transitions.copy()
        moved[source, target] += sign * step_size
        slopes.append(evaluate(learned, moved, with_gradient=False))
    measured = (slopes[0] - slopes[1]) / (2 * step_size)
    worst = max(worst, abs(measured - gradient_transitions[source, target]))
    note(
        f"u[{source}][{target}] = {learned_transitions[source, target]:+.5f}, gradient of the article {gradient_transitions[source, target]:+.6f}, measured slope {measured:+.6f}"
    )
report(
    "3. the gradient of the article is the measured slope of L",
    worst < 1e-3,
    f"{len(chosen) + 6} weights, largest difference {worst:.1e}",
)

# 4. How far the weights of Lindera are from the condition of a minimum: for a
# weight that is not 0 the gradient is -lambda times its sign, and for a
# weight of 0 it is between -lambda and lambda.
far = residual[moving]
inside = np.abs(gradient)[~moving]
note(
    f"4. weights that are not 0 ({moving.sum()}): |gradient + lambda sign| is {far.max():.3f} at most, {far.mean():.4f} on average, "
    f"above 0.1 for {(far > 0.1).sum()}, above 1 for {(far > 1).sum()}"
)
note(
    f"4. weights that are 0 ({(~moving).sum()}): |gradient| is {inside.max():.3f} at most for lambda {COEFFICIENT}, above lambda for {(inside > COEFFICIENT).sum()}"
)

# 5. Another optimizer on the same L(w, u): the weights as the difference of
# two parts that are 0 or more, so that the L1 term is a sum.
used = [(1, 0), (1, 1), (1, 2), (2, 0), (2, 1), (2, 2)]


def unpack(vector):
    positive = vector[: 2 * count].reshape(count, 2)
    negative = vector[2 * count : 4 * count].reshape(count, 2)
    transitions = np.zeros((3, 3))
    rest = vector[4 * count :]
    for number, (source, target) in enumerate(used):
        transitions[source, target] = rest[number] - rest[len(used) + number]
    return positive - negative, transitions


def pack(weights, transitions):
    rest = [max(transitions[source, target], 0.0) for source, target in used] + [
        max(-transitions[source, target], 0.0) for source, target in used
    ]
    return np.concatenate(
        [np.maximum(weights, 0).ravel(), np.maximum(-weights, 0).ravel(), rest]
    )


def objective(vector):
    weights, transitions = unpack(vector)
    loss, gradient, gradient_transitions = evaluate(weights, transitions)
    slope = np.array([gradient_transitions[source, target] for source, target in used])
    return loss + COEFFICIENT * vector.sum(), np.concatenate(
        [
            gradient.ravel() + COEFFICIENT,
            -gradient.ravel() + COEFFICIENT,
            slope + COEFFICIENT,
            -slope + COEFFICIENT,
        ]
    )


if iterations:
    bounds = [(0.0, None)] * (4 * count + 2 * len(used))
    for what, begin in [
        ("from the weights of Lindera", pack(learned, learned_transitions)),
        ("from weights of 0", np.zeros(4 * count + 2 * len(used))),
    ]:
        began = time.time()
        result = minimize(
            objective,
            begin,
            jac=True,
            method="L-BFGS-B",
            bounds=bounds,
            options={
                "maxiter": iterations,
                "maxfun": 3 * iterations,
                "ftol": 1e-13,
                "gtol": 1e-7,
            },
        )
        weights, transitions = unpack(result.x)
        found = evaluate(weights, transitions, with_gradient=False) + penalty(
            weights, transitions
        )
        unigram_found = np.column_stack(
            [features @ weights[:, 0], features @ weights[:, 1]]
        )
        best_found = evaluate(weights, transitions, best=True)
        same = (
            np.abs(path_scores(unigram_found, transitions, predicted) - best_found)
            < 1e-9
        )
        note(
            f"5. {what}: L = {found:.6f} after {result.nit} iterations and {result.nfev} evaluations ({time.time() - began:.0f} s; {result.message}); "
            f"weights that are not 0: {(weights != 0).sum() + (transitions != 0).sum()}; "
            f"the labels of the model of Lindera are still the best labels in {int(same.sum())} of {texts} texts"
        )
        report(
            f"5. the cost of Lindera is the minimum another optimizer finds, {what}",
            abs(total - found) < 1e-3 * total,
            f"Lindera {total:.6f}, found {found:.6f}, Lindera is {(total - found) / found * 100:+.4f}% above",
        )
print(f"failed: {failed}")

#!/usr/bin/env python3
"""The section of the article on training: the formulas, computed with code of its own.

    python -I -B verify_training.py <dump directory> <stderr of verify-training> chunker
    python -I -B verify_training.py <dump directory> <stderr of verify-training> hashed
    python -I -B verify_training.py <dump directory> <stderr of verify-training> exact

`verify-training` (src/main.rs) trains with the released lindera-dependency
of Cargo.toml and writes what was learned. This computes, from those weights and feature
strings alone, what the article says the trainings do, and compares:

chunker
  - the score, the probability and the objective L(w, u) of the article, with
    a forward algorithm written here, against the last cost the optimizer of
    Lindera logged;
  - the forward algorithm and the best labels against a count of every
    sequence of labels, on the short texts;
  - the best labels (a Viterbi written here) against the labels the model
    gives;
  - the condition of a minimum of L(w, u): the gradient of the article,
    against the coefficient of the L1 term.

hashed, exact (the classifier of the parser, with the table of the released
model and with a weight for each pair)
  - the score f(x) of the article, from the weights, against the score the
    model gives;
  - the kernel (1 + s)^2 against the expansion 1 + 3 s + 2 C(s, 2);
  - the objective of the article at the weights of Lindera, against the
    minimum another implementation finds for the same problem (LIBLINEAR,
    through scikit-learn), and the scores of the two.
"""

import itertools
import math
import re
import sys
import time
from pathlib import Path

import numpy as np

dump = Path(sys.argv[1])
log = Path(sys.argv[2])
part = sys.argv[3]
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


def logaddexp(a, b):
    if a == -math.inf:
        return b
    if b == -math.inf:
        return a
    high, low = (a, b) if a > b else (b, a)
    return high + math.log1p(math.exp(low - high))


def chunker():
    coefficient = 0.5  # lambda of the article
    names, rows = {}, []
    with open(dump / "chunker_weights.tsv", encoding="utf-8") as lines:
        for line in lines:
            name, begin, inside = line.rstrip("\n").split("\t")
            names[name] = len(rows)
            rows.append((float(begin), float(inside)))
    weights = np.array(rows)  # [feature string][label], B then I
    transitions = np.zeros((3, 3))  # [from][to]: 0 the start or the end, 1 B, 2 I
    with open(dump / "chunker_transitions.tsv", encoding="utf-8") as lines:
        for line in lines:
            source, target, weight = line.split("\t")
            transitions[int(source), int(target)] = float(weight)
    start, end, step = transitions[0, 1:], transitions[1:, 0], transitions[1:, 1:]
    note(
        f"feature strings {len(names)}, with a weight that is not 0: {(weights != 0).any(axis=1).sum()}, weights that are not 0: {(weights != 0).sum() + (transitions != 0).sum()}"
    )

    expected = np.zeros_like(weights)
    observed = np.zeros_like(weights)
    expected_transitions = np.zeros((3, 3))
    observed_transitions = np.zeros((3, 3))
    loss = 0.0
    texts = words = counted = 0
    worst_count = worst_best = 0.0
    different_labels = different_scores = 0

    def sequence_score(unigram, labels):
        total = start[labels[0]] + end[labels[-1]]
        for position, label in enumerate(labels):
            total += unigram[position][label]
            if position:
                total += step[labels[position - 1]][label]
        return total

    def one(gold, predicted, features):
        nonlocal \
            loss, \
            texts, \
            words, \
            counted, \
            worst_count, \
            worst_best, \
            different_labels, \
            different_scores
        length = len(gold)
        unigram = [weights[ids].sum(axis=0).tolist() for ids in features]
        # Forward: the first word is always B.
        alpha = [[unigram[0][0] + start[0], -math.inf]]
        for position in range(1, length):
            before = alpha[-1]
            alpha.append(
                [
                    unigram[position][label]
                    + logaddexp(before[0] + step[0][label], before[1] + step[1][label])
                    for label in (0, 1)
                ]
            )
        log_z = logaddexp(alpha[-1][0] + end[0], alpha[-1][1] + end[1])
        gold_score = sequence_score(unigram, gold)
        loss += log_z - gold_score
        # Backward, and the expected counts of the gradient.
        beta = [[end[0], end[1]]]
        for position in range(length - 1, 0, -1):
            after = beta[0]
            beta.insert(
                0,
                [
                    logaddexp(
                        step[label][0] + unigram[position][0] + after[0],
                        step[label][1] + unigram[position][1] + after[1],
                    )
                    for label in (0, 1)
                ],
            )
        for position in range(length):
            marginal = [
                0.0
                if alpha[position][label] == -math.inf
                else math.exp(alpha[position][label] + beta[position][label] - log_z)
                for label in (0, 1)
            ]
            ids = features[position]
            np.add.at(expected, (ids, 0), marginal[0])
            np.add.at(expected, (ids, 1), marginal[1])
            np.add.at(observed, (ids, gold[position]), 1.0)
            if position:
                for a in (0, 1):
                    if alpha[position - 1][a] == -math.inf:
                        continue
                    for b in (0, 1):
                        expected_transitions[a + 1, b + 1] += math.exp(
                            alpha[position - 1][a]
                            + step[a][b]
                            + unigram[position][b]
                            + beta[position][b]
                            - log_z
                        )
                observed_transitions[gold[position - 1] + 1, gold[position] + 1] += 1.0
            if position == length - 1:
                expected_transitions[1, 0] += marginal[0]
                expected_transitions[2, 0] += marginal[1]
                observed_transitions[gold[position] + 1, 0] += 1.0
        expected_transitions[0, 1] += 1.0
        observed_transitions[0, 1] += 1.0
        # The best labels, by a Viterbi written here.
        best = [[unigram[0][0] + start[0], -math.inf]]
        back = []
        for position in range(1, length):
            before = best[-1]
            row, links = [], []
            for label in (0, 1):
                from_begin, from_inside = (
                    before[0] + step[0][label],
                    before[1] + step[1][label],
                )
                links.append(0 if from_begin >= from_inside else 1)
                row.append(unigram[position][label] + max(from_begin, from_inside))
            best.append(row)
            back.append(links)
        last = 0 if best[-1][0] + end[0] >= best[-1][1] + end[1] else 1
        best_score = best[-1][last] + end[last]
        path = [last]
        for links in reversed(back):
            path.insert(0, links[path[0]])
        if path != predicted:
            different_labels += 1
            if abs(sequence_score(unigram, predicted) - best_score) > 1e-9:
                different_scores += 1
        # Every sequence of labels, counted one by one, on a short text.
        if length <= 12:
            scores = [
                sequence_score(unigram, [0, *rest])
                for rest in itertools.product((0, 1), repeat=length - 1)
            ]
            highest = max(scores)
            by_count = highest + math.log(
                sum(math.exp(score - highest) for score in scores)
            )
            worst_count = max(worst_count, abs(by_count - log_z))
            worst_best = max(worst_best, abs(highest - best_score))
            counted += 1
        texts += 1
        words += length

    gold, predicted, features = [], [], []
    with open(dump / "chunker_texts.tsv", encoding="utf-8") as lines:
        for line in lines:
            line = line.rstrip("\n")
            if not line:
                if gold:
                    one(gold, predicted, features)
                gold, predicted, features = [], [], []
                continue
            fields = line.split("\t")
            gold.append(0 if fields[0] == "B" else 1)
            predicted.append(0 if fields[1] == "B" else 1)
            features.append(
                np.fromiter(
                    (names[name] for name in fields[2:]),
                    dtype=np.int64,
                    count=len(fields) - 2,
                )
            )
    if gold:
        one(gold, predicted, features)

    penalty = coefficient * (np.abs(weights).sum() + np.abs(transitions).sum())
    total = loss + penalty
    logged = float(
        re.findall(r"best_cost: ([0-9.eE+-]+)", log.read_text(encoding="utf-8"))[-1]
    )
    note(f"texts {texts}, words {words}")
    note(
        f"first term (the sum of -log P): {loss:.9f}; second term (lambda times the sum of |w| and |u|): {penalty:.9f}"
    )
    report(
        "the objective L(w, u) of the article is the cost the optimizer of Lindera logged",
        abs(total - logged) < 1e-6 * logged,
        f"computed here {total:.9f}, logged {logged:.9f}, difference {total - logged:.2e}",
    )
    report(
        "the forward algorithm gives the sum over every sequence of labels",
        worst_count < 1e-9,
        f"{counted} texts of 12 words or fewer, largest difference of log Z {worst_count:.2e}",
    )
    report(
        "the best labels are the best of every sequence of labels",
        worst_best < 1e-9,
        f"{counted} texts, largest difference of the best score {worst_best:.2e}",
    )
    report(
        "the labels the model gives are the best labels",
        different_scores == 0,
        f"{texts} texts; another sequence in {different_labels}, with another score in {different_scores}",
    )

    # The condition of a minimum of L(w, u): for a weight that is not 0 the
    # gradient of the first term is -lambda times its sign; for a weight of 0
    # the gradient is between -lambda and lambda.
    gradient = expected - observed
    moving = weights != 0
    residual = np.abs(gradient + coefficient * np.sign(weights))[moving]
    inside = np.abs(gradient)[~moving]
    report(
        "weights that are not 0: the gradient is -lambda times the sign",
        residual.max() < 0.05,
        f"{moving.sum()} weights, largest |gradient + lambda sign| {residual.max():.4f}, mean {residual.mean():.5f}",
    )
    report(
        "weights that are 0: the gradient is within lambda",
        inside.max() < coefficient + 0.05,
        f"{(~moving).sum()} weights, largest |gradient| {inside.max():.4f} for lambda {coefficient}",
    )
    gradient_transitions = expected_transitions - observed_transitions
    lines = []
    for source in range(3):
        for target in range(3):
            if (
                expected_transitions[source, target]
                or observed_transitions[source, target]
            ):
                lines.append(
                    f"u[{source}][{target}] = {transitions[source, target]:+.4f}, gradient {gradient_transitions[source, target]:+.4f}"
                )
    note("transitions (0 the start or the end, 1 B, 2 I): " + "; ".join(lines))


def fnv1a(data):
    value = 0xCBF29CE484222325
    for byte in data:
        value = ((value ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return value


def classifier(name):
    from scipy import sparse
    from sklearn.svm import LinearSVC

    cost = 0.0015
    with open(dump / f"parser_{name}_summary.tsv", encoding="utf-8") as lines:
        summary = dict(line.rstrip("\n").split("\t") for line in lines)
    bias = float(summary["bias"])
    names, feature_weights = {}, []
    with open(dump / f"parser_{name}_features.tsv", encoding="utf-8") as lines:
        for line in lines:
            feature, weight = line.rstrip("\n").split("\t")
            names[feature] = len(feature_weights)
            feature_weights.append(float(weight))
    feature_weights = np.array(feature_weights)
    count = len(names)
    labels, scores, instances = [], [], []
    with open(dump / f"parser_{name}_instances.tsv", encoding="utf-8") as lines:
        for line in lines:
            fields = line.rstrip("\n").split("\t")
            labels.append(1.0 if fields[0] == "+1" else -1.0)
            scores.append(float(fields[1]))
            instances.append(
                np.fromiter(
                    (names[feature] for feature in fields[2:]),
                    dtype=np.int64,
                    count=len(fields) - 2,
                )
            )
    labels, scores = np.array(labels), np.array(scores)
    total = len(instances)
    note(
        f"instances {total} (+1: {(labels > 0).sum()}), feature strings {count}, bias {bias:.6f}"
    )

    # The kernel of the article against its expansion.
    report(
        "(1 + s)^2 = 1 + 3 s + 2 C(s, 2)",
        all((1 + s) ** 2 == 1 + 3 * s + 2 * math.comb(s, 2) for s in range(2000)),
        "s from 0 to 1,999",
    )

    upper = {}
    row_parts, column_parts = [], []
    if name == "hashed":
        table = np.fromfile(dump / "parser_hashed_pairs.f32", dtype="<f4").astype(
            np.float64
        )
        bits = int(math.log2(len(table)))
        # The key of a feature: its FNV-1a of 64 bits, folded to 32 bits by
        # the exclusive or of its two halves.
        keys = np.array(
            [
                (value ^ (value >> 32)) & 0xFFFFFFFF
                for value in (fnv1a(feature.encode("utf-8")) for feature in names)
            ],
            dtype=np.uint64,
        )
        known = feature_weights != 0  # what the model keeps after training
        training_scores = np.empty(total)
        model_scores = np.empty(total)
    for index, ids in enumerate(instances):
        size = len(ids)
        if size not in upper:
            upper[size] = np.triu_indices(size, 1)
        one, other = upper[size]
        if name == "hashed":
            first, second = keys[ids[one]], keys[ids[other]]
            value = (np.minimum(first, second) << np.uint64(32)) | np.maximum(
                first, second
            )
            value = (value ^ (value >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
            value = (value ^ (value >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
            places = (value >> np.uint64(64 - bits)).astype(np.int64)
            training_scores[index] = (
                bias + feature_weights[ids].sum() + table[places].sum()
            )
            kept = known[ids[one]] & known[ids[other]]
            model_scores[index] = (
                bias + feature_weights[ids].sum() + table[places[kept]].sum()
            )
            column_parts.append(places)
        else:
            ordered = np.sort(ids)
            column_parts.append(ordered[one] * count + ordered[other])
        row_parts.append(np.full(len(one), index, dtype=np.int32))

    if name == "hashed":
        difference = np.abs(model_scores - scores)
        report(
            "f(x) of the article, from the weights, is the score the model gives",
            difference.max() < 1e-3,
            f"largest difference {difference.max():.2e} over {total} decisions",
        )
        drift = np.abs(training_scores - scores)
        note(
            f"the model drops {int((~known).sum())} features without a weight after training, and with them their pairs: "
            f"the score with every pair differs by {drift.max():.4f} at most, {drift.mean():.6f} on average, "
            f"and the answer (the sign) differs in {(np.sign(training_scores) != np.sign(scores)).sum()} decisions"
        )
        own = training_scores
        pair_columns = np.concatenate(column_parts)
        pair_count = len(table)
        squares = bias**2 + (feature_weights**2).sum() / 3 + (table**2).sum() / 2
    else:
        own = scores
        keys_of_pairs = np.concatenate(column_parts)
        del column_parts
        unique, pair_columns = np.unique(keys_of_pairs, return_inverse=True)
        del keys_of_pairs
        pair_count = len(unique)
        squares = (
            bias**2
            + float(summary["feature_squares"]) / 3
            + float(summary["pair_squares"]) / 2
        )
        note(
            f"pairs of features in the decisions: {pair_count}, with a weight in the model: {summary['pair_weights']}"
        )
    pair_rows = np.concatenate(row_parts)
    del row_parts

    # The decisions in the space of the kernel: 1 for the bias, the square
    # root of 3 for a feature, the square root of 2 for a pair (times how many
    # pairs of the decision fall on the place, in the hashed table).
    feature_rows = np.repeat(
        np.arange(total, dtype=np.int32), [len(ids) for ids in instances]
    )
    feature_columns = np.concatenate(instances) + 1
    rows = np.concatenate([np.arange(total, dtype=np.int32), feature_rows, pair_rows])
    columns = np.concatenate(
        [np.zeros(total, dtype=np.int64), feature_columns, pair_columns + 1 + count]
    )
    values = np.concatenate(
        [
            np.ones(total),
            np.full(len(feature_rows), math.sqrt(3)),
            np.full(len(pair_rows), math.sqrt(2)),
        ]
    )
    matrix = sparse.csr_matrix(
        (values, (rows, columns)), shape=(total, 1 + count + pair_count)
    )
    del rows, columns, values, pair_rows, pair_columns
    note(
        f"matrix of the decisions: {matrix.shape[0]} x {matrix.shape[1]}, {matrix.nnz} values"
    )

    # The kernel against the dot product of two decisions, on a sample.
    random = np.random.default_rng(0)
    worst = 0.0
    for _ in range(2000):
        a, b = random.integers(0, total, size=2)
        dot = matrix[a].multiply(matrix[b]).sum()
        shared = len(set(instances[a].tolist()) & set(instances[b].tolist()))
        worst = max(worst, abs(dot - (1 + shared) ** 2) / (1 + shared) ** 2)
    if name == "exact":
        report(
            "the dot product of two decisions is (1 + s)^2",
            worst < 1e-9,
            f"2,000 pairs of decisions, largest relative difference {worst:.2e}",
        )
    else:
        note(
            f"with the hashed table the dot product differs from (1 + s)^2 by {worst:.2e} at most (relative), on 2,000 pairs of decisions"
        )

    def objective(norm_squared, decision_scores):
        hinge = np.maximum(0.0, 1.0 - labels * decision_scores)
        return 0.5 * norm_squared + cost * hinge.sum(), hinge

    of_lindera, hinge = objective(squares, own)
    note(
        f"Lindera: objective {of_lindera:.6f} (half the squared norm {0.5 * squares:.6f}, cost times the losses {cost * hinge.sum():.6f}); "
        f"decisions with a loss {(hinge > 0).sum()}, answered wrongly {(labels * own <= 0).sum()}"
    )

    began = time.time()
    solver = LinearSVC(
        loss="hinge",
        penalty="l2",
        dual=True,
        C=cost,
        fit_intercept=False,
        tol=1e-5,
        max_iter=200000,
        random_state=0,
    )
    solver.fit(matrix, labels)
    vector = solver.coef_.ravel()
    other_scores = matrix @ vector
    of_other, other_hinge = objective(float(vector @ vector), other_scores)
    note(
        f"LIBLINEAR: objective {of_other:.6f}, in {time.time() - began:.0f} s and {int(np.max(solver.n_iter_))} iterations; "
        f"decisions with a loss {(other_hinge > 0).sum()}, answered wrongly {(labels * other_scores <= 0).sum()}"
    )
    gap = (of_lindera - of_other) / of_other
    report(
        "the objective at the weights of Lindera is the minimum another solver finds",
        abs(gap) < 0.01,
        f"Lindera {of_lindera:.6f}, LIBLINEAR {of_other:.6f}, relative difference {gap:+.5f}",
    )
    difference = np.abs(own - other_scores)
    report(
        "the scores of the two solvers agree",
        difference.max() < 0.15,
        f"largest difference {difference.max():.4f}, mean {difference.mean():.5f}, same answer in {(np.sign(own) == np.sign(other_scores)).sum()} of {total} decisions",
    )


if part == "chunker":
    chunker()
else:
    classifier(part)
print(f"failed: {failed}")

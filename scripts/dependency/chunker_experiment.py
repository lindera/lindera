#!/usr/bin/env python3
"""Trains and evaluates the chunker of lindera-dependency for one setting.

The driver of chunker_experiments.sh. Every number comes from the
`lindera dependency` command (`train-chunker`, `chunk`, `evaluate`).

Usage:
    python3 -I -B chunker_experiment.py cv <command> <folds directory> <work directory> <name> [train-chunker options...]
    python3 -I -B chunker_experiment.py full <command> <lattice directory> <work directory> <name> <files> [train-chunker options...]
    python3 -I -B chunker_experiment.py compare <command> <work directory> <first name> <second name>
    python3 -I -B chunker_experiment.py model <command> <lattice directory> <work directory> <name> <files> [--baseline <name>] [--expect <file>] [train-chunker options...]

cv       Trains on fold<i>.train.lattice and segments fold<i>.test.lattice
         again, for the 10 folds `lindera dependency split` writes. The
         outputs and the answers are joined in the order of the folds under
         <work directory>/cv/<name>/ and evaluated as one file.
full     Trains on <lattice directory>/ja_gsd-ud-train.lattice and evaluates
         on <files>: names without extension, separated by commas.
compare  Compares the outputs of two settings of `cv` on the same answer:
         the pairs of sentences by their segmentation, and the p-value of
         McNemar's exact test.
model    Trains on <lattice directory>/ja_gsd-ud-train.lattice as `full`
         does, then the parser with the chunker in its file (`train-parser
         --chunker`, the defaults), as build_model.sh makes a model, and
         parses <files> from the bunsetsu of the answer and from the
         morphemes. Prints the iterations, the time of the training of the
         chunker with the number of CPUs and the load average before it, the
         last best cost the optimizer logged, the size of the chunker and of
         the model file and its SHA-256; then, for each file, the dependency
         accuracy of level 1, the end-to-end accuracy and the chunking F, as
         model_accuracy.py counts them. With --baseline, each file also has
         the pairs with the output from the morphemes of the model <name>
         (the first of each pair), by segmentation and by end-to-end arc,
         with McNemar's exact test. With --expect, the counts have to be
         those of the file, in the format of model_accuracy_<dictionary>.json.

Each call prints one line, and `model` one line per file more. The size of
a model is read from what `train-chunker` writes to the standard error.
"""

import hashlib
import json
import os
import subprocess
import sys
import time

FOLDS = 10


def run(args):
    return subprocess.run(args, check=True, capture_output=True, text=True)


def train(command, data, model, options):
    """Trains a model; returns the lines `key: value` of the summary."""
    result = run(
        [command, "dependency", "train-chunker", "--input", data, "--output", model]
        + options
    )
    summary = {}
    for line in result.stderr.split("\n"):
        if ": " in line:
            key, value = line.rsplit(": ", 1)
            summary[key] = value
    return summary


def evaluate(command, gold, system):
    result = run(
        [
            command,
            "dependency",
            "evaluate",
            "--gold",
            gold,
            "--system",
            system,
            "--json",
        ]
    )
    return json.loads(result.stdout)


def chunking(evaluation):
    """The chunking accuracy of an evaluation, as one line."""
    c = evaluation["chunking"]
    sentences = c["sentences"]
    return (
        f"F {100 * c['f_score']:.2f}"
        f" P {100 * c['precision']:.2f} ({c['correct']}/{c['system']})"
        f" R {100 * c['recall']:.2f} ({c['correct']}/{c['gold']})"
        f" sentences {sentences['correct']}/{sentences['total']}"
    )


def cv(argv):
    command, folds, work, name, options = argv[0], argv[1], argv[2], argv[3], argv[4:]
    out = os.path.join(work, "cv", name)
    os.makedirs(out, exist_ok=True)
    features = weights = 0
    system_path = os.path.join(out, "system.lattice")
    gold_path = os.path.join(out, "gold.lattice")
    with (
        open(system_path, "w", encoding="utf-8") as system,
        open(gold_path, "w", encoding="utf-8") as gold,
    ):
        for fold in range(FOLDS):
            model = os.path.join(out, f"fold{fold}.model")
            summary = train(
                command,
                os.path.join(folds, f"fold{fold}.train.lattice"),
                model,
                options,
            )
            features += int(summary["feature strings"])
            weights += int(summary["weights"])
            test = os.path.join(folds, f"fold{fold}.test.lattice")
            output = os.path.join(out, f"fold{fold}.out.lattice")
            run(
                [
                    command,
                    "dependency",
                    "chunk",
                    "--model",
                    model,
                    "--input",
                    test,
                    "--output",
                    output,
                ]
            )
            with open(output, encoding="utf-8") as f:
                system.write(f.read())
            with open(test, encoding="utf-8") as f:
                gold.write(f.read())
            os.remove(model)
            os.remove(output)
    evaluation = evaluate(command, gold_path, system_path)
    print(
        f"cv {name}: {chunking(evaluation)}"
        f" features/fold {features // FOLDS} weights/fold {weights // FOLDS}",
        flush=True,
    )


def full(argv):
    command, data, work, name = argv[0], argv[1], argv[2], argv[3]
    files, options = argv[4].split(","), argv[5:]
    out = os.path.join(work, "full", name)
    os.makedirs(out, exist_ok=True)
    model = os.path.join(out, "chunker.model")
    summary = train(
        command, os.path.join(data, "ja_gsd-ud-train.lattice"), model, options
    )
    print(
        f"full {name}: iterations {summary['iterations']}"
        f" features {summary['feature strings']}"
        f" weights {summary['weights']} bytes {summary['bytes']}",
        flush=True,
    )
    for file in files:
        gold = os.path.join(data, f"{file}.lattice")
        output = os.path.join(out, f"{file}.lattice")
        run(
            [
                command,
                "dependency",
                "chunk",
                "--model",
                model,
                "--input",
                gold,
                "--output",
                output,
            ]
        )
        print(
            f"full {name} {file}: {chunking(evaluate(command, gold, output))}",
            flush=True,
        )


def compare(argv):
    command, work, first, second = argv
    gold = os.path.join(work, "cv", first, "gold.lattice")
    result = run(
        [
            command,
            "dependency",
            "evaluate",
            "--gold",
            gold,
            "--system",
            os.path.join(work, "cv", first, "system.lattice"),
            "--compare",
            os.path.join(work, "cv", second, "system.lattice"),
            "--json",
        ]
    )
    comparison = json.loads(result.stdout)
    first_f = 100 * comparison["first"]["chunking"]["f_score"]
    second_f = 100 * comparison["second"]["chunking"]["f_score"]
    pairs = comparison["paired_segmentations"]
    print(
        f"compare {first} ({first_f:.2f}) and {second} ({second_f:.2f}):"
        f" segmentations both {pairs['both']} first only {pairs['first_only']}"
        f" second only {pairs['second_only']} neither {pairs['neither']}"
        f" p {pairs['p_value']:.4f}",
        flush=True,
    )


def parsed(command, layer, model_file, gold, output):
    """Parses a lattice file from an input layer, as model_accuracy.py does,
    and evaluates the output."""
    run(
        [
            command,
            "dependency",
            "parse",
            "--input-layer",
            layer,
            "--model",
            model_file,
            "--input",
            gold,
            "--output",
            output,
        ]
    )
    return evaluate(command, gold, output)


def pairs(kind, pair):
    """A kind of pairs of `evaluate --compare`, as one part of a line."""
    return (
        f"{kind} first only {pair['first_only']} second only {pair['second_only']}"
        f" p {pair['p_value']:.4f}"
    )


def model(argv):
    command, data, work, name = argv[0], argv[1], argv[2], argv[3]
    files, rest = argv[4].split(","), argv[5:]
    baseline = expect = None
    while rest[:1] in (["--baseline"], ["--expect"]):
        if rest[0] == "--baseline":
            baseline = rest[1]
        else:
            expect = rest[1]
        rest = rest[2:]
    options = rest
    # The parser is trained for the same dictionary as the chunker.
    named = []
    if "--dictionary-name" in options:
        at = options.index("--dictionary-name")
        named = options[at : at + 2]
    out = os.path.join(work, "model", name)
    os.makedirs(out, exist_ok=True)
    train_file = os.path.join(data, "ja_gsd-ud-train.lattice")
    chunker = os.path.join(out, "chunker.model")

    load = os.getloadavg()[0]
    started = time.monotonic()
    result = run(
        [command, "dependency", "train-chunker", "--input", train_file]
        + ["--output", chunker]
        + options
    )
    seconds = time.monotonic() - started
    with open(os.path.join(out, "train-chunker.log"), "w", encoding="utf-8") as f:
        f.write(result.stderr)
    summary = {}
    cost = "none"
    for line in result.stderr.split("\n"):
        if line.startswith("iter: "):
            cost = line.split("best_cost: ", 1)[1].split(",", 1)[0]
        elif ": " in line:
            key, value = line.rsplit(": ", 1)
            summary[key] = value
    model_file = os.path.join(out, "dependency.model")
    run(
        [command, "dependency", "train-parser"]
        + named
        + ["--input", train_file, "--chunker", chunker, "--output", model_file]
    )
    with open(model_file, "rb") as f:
        model_bytes = f.read()
    print(
        f"model {name}: iterations {summary['iterations']} seconds {seconds:.1f}"
        f" cpus {os.cpu_count()} load {load:.2f} cost {cost}"
        f" features {summary['feature strings']} weights {summary['weights']}"
        f" chunker bytes {summary['bytes']} model bytes {len(model_bytes)}"
        f" sha256 {hashlib.sha256(model_bytes).hexdigest()}",
        flush=True,
    )

    counts = {}
    for file in files:
        gold = os.path.join(data, f"{file}.lattice")
        given = parsed(
            command,
            "bunsetsu",
            model_file,
            gold,
            os.path.join(out, f"{file}.gold.lattice"),
        )
        end_output = os.path.join(out, f"{file}.end.lattice")
        end = parsed(command, "morphemes", model_file, gold, end_output)
        level1 = given["dependency"]["level1"]
        arcs = end["end_to_end"]["arcs"]
        counts[file] = {
            "level 1": [level1["correct"], level1["total"]],
            "end to end": [arcs["correct"], arcs["total"]],
            "chunking F": f"{100 * end['chunking']['f_score']:.2f}",
        }
        line = (
            f"model {name} {file}:"
            f" level 1 {100 * level1['correct'] / level1['total']:.2f}"
            f" ({level1['correct']}/{level1['total']})"
            f" end to end {100 * arcs['correct'] / arcs['total']:.2f}"
            f" ({arcs['correct']}/{arcs['total']})"
            f" chunking F {counts[file]['chunking F']}"
        )
        if baseline is not None:
            comparison = json.loads(
                run(
                    [
                        command,
                        "dependency",
                        "evaluate",
                        "--gold",
                        gold,
                        "--system",
                        os.path.join(work, "model", baseline, f"{file}.end.lattice"),
                        "--compare",
                        end_output,
                        "--json",
                    ]
                ).stdout
            )
            line += (
                f"; against {baseline}:"
                f" {pairs('segmentations', comparison['paired_segmentations'])},"
                f" {pairs('arcs', comparison['paired_arcs'])}"
            )
        print(line, flush=True)

    if expect is not None:
        with open(expect, encoding="utf-8") as f:
            expected = json.load(f)
        if counts != expected:
            print(
                f"model {name}: the counts are NOT those of {os.path.basename(expect)}"
            )
            sys.exit(1)
        print(f"model {name}: the counts are those of {os.path.basename(expect)}")


if __name__ == "__main__":
    {"cv": cv, "full": full, "compare": compare, "model": model}[sys.argv[1]](
        sys.argv[2:]
    )

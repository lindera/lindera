#!/usr/bin/env python3
"""The sentences per second of an embedding model on the CPU (one thread and
all threads), on the sentences of the test file of UD Japanese-GSD: the row of
the article's table that compares the dependency parsing with a vector search.
The models are read from the local cache of Hugging Face (no network).

    HF_HUB_OFFLINE=1 <venv>/bin/python -I -B speed_embedding.py <ja_gsd-ud-test.conllu> <model>

The article measured intfloat/multilingual-e5-base with PyTorch 2.15.0 (CPU)
and sentence-transformers 6.3.0, with no quantization.
"""

import os
import sys
import time
from pathlib import Path

import torch
from sentence_transformers import SentenceTransformer

conllu, name = sys.argv[1], sys.argv[2]
with open(conllu, encoding="utf-8") as lines:
    sentences = [
        "passage: " + line[len("# text = ") :].rstrip("\n")
        for line in lines
        if line.startswith("# text = ")
    ]
start = time.perf_counter()
model = SentenceTransformer(name, device="cpu")
load = Path("/proc/loadavg").read_text().split()[0]
print(
    f"{name}: load {time.perf_counter() - start:.1f} s, parameters {sum(p.numel() for p in model.parameters()):,}, cpus {os.cpu_count()}, load average {load}"
)
for threads in (1, torch.get_num_threads()):
    torch.set_num_threads(threads)
    model.encode(sentences[:32], batch_size=32)
    for batch in (1, 32):
        times = []
        for _ in range(3):
            start = time.perf_counter()
            model.encode(sentences, batch_size=batch)
            times.append(time.perf_counter() - start)
        best = min(times)
        print(
            f"threads {threads}, batch {batch}: best {best:.2f} s for {len(sentences)} sentences ({len(sentences) / best:,.0f} sentences/s)"
        )

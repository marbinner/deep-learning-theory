---
type: paper
title: "The FineWeb Datasets: Decanting the Web for the Finest Text Data at Scale"
authors: [Guilherme Penedo, Hynek Kydlíček, Loubna Ben Allal, Anton Lozhkov, Margaret Mitchell, Colin Raffel, Leandro Von Werra, Thomas Wolf]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024), Datasets and Benchmarks Track"
arxiv: "2406.17557"
summary: Introduces FineWeb, a 15-trillion token corpus from 96 Common Crawl snapshots filtered and deduplicated for language-model pretraining, with ablation models that compare its curation choices.
review: draft
---

## What it shows

- FineWeb is a 15-trillion token dataset of text from 96 Common Crawl snapshots, large enough to train a Chinchilla-optimal model of more than 500 billion parameters, and FineWeb-Edu is a 1.3-trillion token subset that a classifier rates as educational (Section 1).
- The curation is chosen by data-ablation experiments: models with the same architecture and number of tokens are trained on versions of the data that differ in one processing step, and their average scores on a fixed set of benchmarks are compared (Section 3.1).
- The ablation models have 1.71B parameters, the Llama architecture, a sequence length of 2048 and the GPT-2 tokenizer, and are trained on about 28 billion tokens for the filtering experiments and up to 350 billion for later ones (Section 3.1).
- Models trained on FineWeb outperform models trained on other public web-based pretraining datasets, and models trained on FineWeb-Edu do substantially better on knowledge- and reasoning-intensive benchmarks (Sections 1 and 4).

## Limits

- The paper compares datasets by the benchmark scores of small ablation models; it does not give a theory of which property of the data produces the difference.
- FineWeb is a snapshot of Common Crawl filtered by heuristics, so a model trained on it inherits the coverage and the biases of that snapshot; the paper reports a bias analysis rather than a guarantee (Section 5).
- The dataset is not the one used in the citing statement's runs if the statement's source names a different corpus; this note defines only the corpus that the paper releases.
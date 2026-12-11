---
type: paper
title: "The Stack: 3 TB of permissively licensed source code"
authors: [Denis Kocetkov, Raymond Li, Loubna Ben Allal, Jia Li, Chenghao Mou, Carlos Muñoz Ferrandis, Yacine Jernite, Margaret Mitchell, Sean Hughes, Thomas Wolf, Dzmitry Bahdanau, Leandro von Werra, Harm de Vries]
year: 2022
venue: "Transactions on Machine Learning Research (TMLR), 2023"
arxiv: "2211.15533"
summary: Releases The Stack, a 3.1 TB dataset of permissively licensed source code in 30 programming languages, with a near-deduplicated version and a data governance plan.
review: draft
---

## What it shows

- The Stack is a 3.1 TB dataset of permissively licensed source code in 30 programming languages, collected from repositories on GitHub and released with a near-deduplicated version (Section 1 and Section 3.1).
- The collection starts from repository names in GHArchive between 2015 and 2022, clones 137.36M repositories, keeps files that are unique by git hash, and filters by licence detected with the go-license-detector, taking GHArchive's licence where the owner set one (Section 3.1).
- The paper trains 350M-parameter decoder-only transformers on Python subsets and reports that removing near-duplicates improves performance in all its experiments, and that permissively licensed data alone reproduces previously reported results on HumanEval and [[MBPP]] (Section 4).
- It includes a data governance plan with a tool that tells a developer whether their code is in the dataset, and a separate process by which they can have it removed (Sections 1 and 3.2).

## Limits

- The dataset is a snapshot of public repositories; files are deduplicated exactly by git hash, and the paper reports an additional near-deduplicated version and measures the effect of near-deduplication on its benchmarks.
- The licence filter keeps permissively licensed files, so the corpus is not a sample of all public code and its distribution depends on which licences the filter admits (Section 3.1).
- The training experiments are at 350M parameters on Python subsets; the paper does not report how a model trained on other languages behaves.
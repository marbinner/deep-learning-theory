---
type: paper
title: "The CLRS Algorithmic Reasoning Benchmark"
authors: ["Petar Veličković", "Adrià Puigdomènech Badia", "David Budden", "Razvan Pascanu", "Andrea Banino", "Misha Dashevskiy", "Raia Hadsell", "Charles Blundell"]
year: 2022
venue: "International Conference on Machine Learning (ICML 2022)"
arxiv: "2205.15659"
summary: "A benchmark of trajectories from 30 classical algorithms with intermediate hints: five baseline architectures are evaluated, and out-of-distribution generalisation proves far from solved, about 50% micro-F1 at four times the training size."
review: draft
---

## What it shows

- Builds CLRS-30, a benchmark of input/output pairs and intermediate trajectory states — the hints — for 30 algorithms from the Introduction to Algorithms textbook, spanning its eight algorithm types — sorting, searching, divide and conquer, greedy, dynamic programming, graphs, strings and geometry — encoded as graphs with node, edge and graph features (Sections 2 and 3).
- Argues that hints are fundamental to progress: the underlying algorithm may not be statistically identifiable from a small set of input/output pairs, and most of the generalisation of an end-to-end model happens in distribution (Section 3.2).
- Evaluates five baselines — MPNN, PGN, Deep Sets, GAT and Memory Networks — trained with noisy teacher forcing on hints decoded and encoded, on in-distribution validation and out-of-distribution test inputs four times the training size (Section 4).
- Reports that the MPNN appears to dominate in distribution, above 90% F1 on nearly all tasks, but cannot transfer to graphs four times larger, where the PGN takes over as the most performant model on average, and that GNN models outperform models like Deep Sets and Memory Networks out of distribution (Sections 4.3 and 4.4).
- Reports that the out-of-distribution version of the benchmark is highly challenging: even simple scenarios are fit to about 50% micro-F1, with the processor struggling on tasks requiring long rollouts such as depth-first search, or recursive reasoning such as quicksort (Section 4.4).

## Limits

The benchmark paper evaluates baselines; it states no theory of algorithmic alignment and proves nothing about what makes an architecture align. Its data generation favours graph neural network executors by construction — the algorithms are encoded over graphs, and the paper says the format can be adapted to other architectures (Section 3.1) — so results on it measure performance within that representation. The models are trained with the hints as supervision, so the experiments say what a hint-trained model can do, not what a network can learn from input/output pairs alone.

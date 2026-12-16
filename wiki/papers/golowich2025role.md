---
type: paper
title: "The Role of Sparsity for Length Generalization in LLMs"
authors: [Noah Golowich, Samy Jelassi, David Brandfonbrener, Sham M. Kakade, Eran Malach]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML 2025), PMLR 267:19809-19840"
arxiv: "2502.16792"
summary: Proves that an idealized attention class length-generalizes on tasks whose label depends on a fixed number of previous tokens, and measures that sparsity on synthetic tasks and on language modelling.
review: draft
---

## What it shows

- Introduces $k$-sparse planted correlation distributions (Definition 3.2): each sequence has a background distribution for most tokens and $k$ planted tokens on which the label depends; $k$ does not grow with the sequence length.
- Proves that a $k$-sparse functional attention class that is local and relative length-generalizes on $k$-sparse planted-correlation ensembles satisfying the realizability (Assumption 4.1) and coverage (Assumption 4.2) assumptions, when the locality bound divides the difference between the training and test lengths and the training length is at least four times the locality bound (Theorem 4.3), with an error bound that has no explicit dependence on $k$.
- Shows that if any one of the main assumptions of Theorem 4.3 is removed, length generalization can fail (Section C.2), and that a theoretical abstraction of position coupling removes the locality requirement (Proposition 4.4).
- Experiments on a sparse parity task show that when the training sparsity is at most 8, length generalization to 500 tokens holds while the test sparsity stays at or below the training sparsity, and deteriorates rapidly above it, for a decoder-only transformer with RoPE and PoSE (Section 5.1).
- On C4 with a model trained at context length 64, five influential tokens beyond the training window recover, up to noise, the cross-entropy loss improvement that the full 128-token context gives (Section 5.3), which the source reads as evidence for the hypothesis that the dependence on far-past tokens is sparse.

## Limits

The guarantee is for an idealized attention class, not for transformers trained by gradient descent: the learner is population risk minimization over a hypothesis class, and realizability is assumed. The locality assumption of Theorem 4.3 is violated in practice, as the source itself states, and is removed only by an abstraction of position coupling. The experiments measure sparsity and position coupling, not pruning of weights; the word "sparse" in the title is the sparsity $k$ of the task's dependency structure.

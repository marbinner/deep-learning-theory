---
type: paper
title: "How Transformers Learn Causal Structure with Gradient Descent"
authors: [Eshaan Nichani, Alex Damian, Jason D. Lee]
year: 2024
venue: "International Conference on Machine Learning 2024 (ICML 2024)"
arxiv: "2402.14735"
summary: "Proves that a reduced two-layer attention model, trained one layer after the other on sequences whose tokens depend on a hidden tree of earlier tokens, stores the tree in its first layer and predicts nearly as well as possible."
review: draft
---

## What it shows

- Introduces a task in which every token is drawn given an earlier parent token. Which position is the parent of which is the same in all sequences and hidden from the model. The rule by which a token follows from its parent is drawn anew for every sequence (Section 2.2, Task 1). Markov chains and in-context lists of input-output pairs are special cases.
- Proves for a reduced model with two trained matrices that population gradient descent, first on one matrix and then on the other, puts each position's parent into the first attention layer and reaches a loss close to the smallest possible one (Theorem 1). For a Markov chain the result is an induction head.
- Shows why: the gradient of the first layer gives every earlier position a score. At the parent the score is a mutual information. At any other position it is at most the mean of two such numbers, and information can only be lost along a chain, so the parent has the largest score (Section 5.1, Lemmas 3, 5 and 6).
- Proves that the trained model also predicts well on transition rules far from those it was trained on, as long as no transition is too unlikely (Theorem 2).
- Observes the same structure in two-layer models with all weights trained together from zero (Section 3.1, Figures 2 and 6), and also in a standard two-layer transformer with feed-forward layers (Appendix C, Figure 8).
- When every token has several parents, constructs a solution with one first-layer head for each parent, and observes in three trained examples that each head takes one parent (Section 6, Figures 5 and 7).

## Limits

- The theorem trains two blocks of the weights and fixes all others at the values that the experiments suggest. It has one head in each layer.
- The two matrices are trained one after the other, from a chosen start, with the exact population gradient. For a finite number of sequences the authors give a sketch, in which the second stage is a single large step (Appendix I).
- The theorem says that suitable learning rates and stopping times exist. The proof gives an upper bound on the times, in terms of the length of the sequence.
- The case of several parents has no proof. The authors write that the training must break the symmetry between the heads, and leave this for future work (Section 6).

---
type: paper
title: "Neural Word Embedding as Implicit Matrix Factorization"
authors: ["Omer Levy", "Yoav Goldberg"]
year: 2014
venue: "Advances in Neural Information Processing Systems 27 (NIPS 2014)"
aliases: ["Levy and Goldberg (2014)"]
url: "https://proceedings.neurips.cc/paper_files/paper/2014/hash/b78666971ceae55a8e87efb7cbfd9ad4-Abstract.html"
summary: Shows that skip-gram with negative sampling implicitly factorizes a word-context matrix of pointwise mutual information shifted by a constant.
review: draft
---

## What it shows

- The global objective of skip-gram with negative sampling is optimized, for an embedding dimension large enough to reconstruct the matrix exactly, by setting every word-context product to the pointwise mutual information of the pair minus the logarithm of the number of negative samples (Section 3.1, Equations (6) and (7)). The source calls the matrix that the method is factorizing the shifted PMI matrix.
- The same derivation, applied to noise-contrastive estimation, gives the log conditional probability of a word given its context, shifted by the same constant (Section 3.1, Equation (8)).
- With a finite dimension the objective is a weighted matrix factorization: the loss of a pair grows with its number of observations, so frequent pairs are fitted more closely than rare ones (Section 3.2).
- Shifted positive PMI, the positive part of the shifted PMI matrix, is sparse and comes within a fraction of a percent of the optimal value of the objective, better than SVD of the same matrix at the dimensions tried (Section 5.1, Table 1).
- On word similarity and analogy tasks, truncated SVD of the shifted positive PMI matrix is at least as good as skip-gram with negative sampling on two word similarity datasets and worse on analogies; the source conjectures that the difference comes from the weighting of the factorization (Section 5.2, Table 2).
- An explicit construction of word representations from counts: the rows of the shifted positive PMI matrix, and the rows of its truncated SVD (Sections 4.1 and 4.2).

## Limits

- The characterization of the optimum assumes that the embedding dimension is large enough for the matrix to be reconstructed exactly; the source says that when it is not, the products must deviate from the optimal values and the objective becomes a weighted approximation (Section 3.2).
- The derivation is about the optimum of the objective, not about the trajectory of the stochastic gradient updates that are used in practice: the source says it is not aware of a formal proof that the method maximizes the dot product of similar words (Section 2).
- The experiments are on one corpus, English Wikipedia with 1.5 billion tokens and a vocabulary of 189,533 terms, with three values of the number of negative samples and embedding dimensions of 100, 500 and 1000 (Section 5).
- The conjecture that the weighting explains the advantage on analogies is offered as a conjecture and is not tested (Sections 1 and 5.2).

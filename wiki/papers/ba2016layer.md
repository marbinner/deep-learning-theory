---
type: paper
title: "Layer Normalization"
authors:
  - Jimmy Lei Ba
  - Jamie Ryan Kiros
  - Geoffrey E. Hinton
year: 2016
venue: "arXiv preprint"
arxiv: "1607.06450"
summary: Introduces layer normalization, which standardizes the summed inputs of a layer over its hidden units on a single training case, and derives its invariance to rescaling and shifting the weight matrix.
review: draft
---

## What it shows

- It defines layer normalization: the mean and variance are computed over all hidden units of a layer for one training case (Section 3, Eq. 3), and each unit then has its own learned gain and bias (Section 5.1, Eq. 5).
- It derives the invariances of the method: the output is unchanged when the whole weight matrix is scaled by a constant or when all incoming weights are shifted by a constant vector, and when an individual training case is rescaled (Section 5.1, Eqs. 6 and 7 and Table 1).
- In recurrent networks, it reports that layer normalization stabilizes the hidden-state dynamics and reduces training time on several sequence tasks (Sections 3.1 and 6).
- It reports that the normalization can be applied with a mini-batch of size one, unlike batch normalization, whose statistics depend on the mini-batch (Section 3).

## Limits

The paper proves no theorem about optimization: the invariances are algebraic identities derived in Section 5.1, and the geometry of Section 5.2 is an analysis of the parameter space, not a convergence result. The experiments are on order embeddings, reading comprehension, skip-thought vectors, DRAW, handwriting generation and permutation-invariant MNIST, with the architectures and settings of Section 6 and the supplementary material; its experiment with convolutional networks is preliminary, gives no numbers, and reports that batch normalization outperformed layer normalization there. The reduction of "covariate shift" is its stated motivation, not a measured effect.

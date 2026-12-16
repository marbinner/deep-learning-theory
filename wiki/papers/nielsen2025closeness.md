---
type: paper
title: "When Does Closeness in Distribution Imply Representational Similarity? An Identifiability Perspective"
authors: [Beatrix M. G. Nielsen, Emanuele Marconato, Andrea Dittadi, Luigi Gresele]
year: 2025
venue: arXiv preprint
arxiv: "2506.03784"
summary: Shows that small KL divergence between two models of a softmax family need not imply similar representations, defines a distributional distance that does bound representational dissimilarity, and tests the claim on trained classifiers.
review: draft
---

> [!notation]
> - $M$ — the dimension of the representation space.

## What it shows

- For the canonical softmax model family over a finite label set, equal conditional distributions determine the embeddings and unembeddings up to invertible linear transformations under a diversity condition (Section 2, Theorem 2.2).
- A small KL divergence between two model distributions does not guarantee similar representations: with representation dimension $M \ge 2$ and at least $M+1$ labels, there are pairs of models whose KL divergence tends to zero while their embeddings stay fixed and are not linearly equivalent (Section 3, Theorem 3.1).
- On a dataset with one label per unique input, two models can obtain arbitrarily small cross-entropy loss while their representations are far from linearly equivalent (Section 3, Corollary 3.2).
- A log-likelihood variance distance between distributions bounds the representational dissimilarity of models that satisfy the paper's diversity and non-degeneracy conditions (Section 4, Definitions 4.4 and 4.6, Theorem 4.7).
- In experiments on CIFAR-10, pairs of models with similar test loss have dissimilar representations; on synthetic data, wider networks have lower distributional distance and more similar representations (Section 5).

## Limits

- The paper's main formal results are about the full conditional distributions or the population objective. Its experiments are evidence about trained networks and not a finite-sample identifiability theorem.
- The distributional distance used in Theorem 4.7 needs all labels but one and a diversity condition that may fail for standard image classifiers when the number of classes is smaller than the representation dimension (Section 6).
- The authors say the bound in Theorem 4.7 is not tight and that extending the analysis to earlier layers is left open (Section 6).

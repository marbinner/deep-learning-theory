---
type: paper
title: "Kernelized Concept Erasure"
authors: [Shauli Ravfogel, Francisco Vargas, Yoav Goldberg, Ryan Cotterell]
year: 2022
venue: "EMNLP 2022"
arxiv: "2201.12191"
summary: "Kernelizes linear concept erasure and finds that neutralizing gender with one kernel hinders same-kernel recovery for most kernels, but not different nonlinear predictors or an MLP, with some transfer to sigmoid and linear kernels."
review: draft
---

## What it shows

- Formulates linear concept erasure as a maximin game between an orthogonal projection matrix that neutralizes a concept subspace and a linear predictor that recovers the concept (Section 2.2), and kernelizes the game in a reproducing kernel Hilbert space (Section 3).
- Proves a representer-theorem-like lemma for the kernelized game and shows that the RKHS game has the same local optima as a finite-dimensional game over the kernel Gram matrix, whose objective can be computed in quartic time in the number of training representations before the Nyström approximation (Lemmas 1 and 2, Theorem 1, Proposition 1).
- Reports that on gender-labeled GloVe representations a kernelized adversary classifies gender with over 99% accuracy when the erasure function is linear, evidence that gender is encoded nonlinearly (Section 1 and Section 5).
- Finds that neutralizing gender with one kernel hinders recovery by an adversary using the same kernel and hyperparameters for most but not all kernels, does not transfer to different nonlinear predictors, to the same family with other hyperparameters, or to a one-hidden-layer MLP, which recovers gender with 97% accuracy, while some transfer to sigmoid and linear kernel adversaries is reported; it concludes that exhaustive erasure of a nonlinearly encoded concept remains open (Section 5.2 and Section 7).

## Limits

The experiments remove binary gender from uncased GloVe and pre-trained BERT representations; the authors note that gender is not binary as a limitation. Protection is strongest against adversaries in the chosen kernel and its hyperparameters, with some reported transfer to sigmoid and linear kernel adversaries, and the paper says protection against a diverse set of nonlinear adversaries remains an open problem.

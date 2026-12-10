---
type: paper
title: "A PAC-Bayesian Approach to Spectrally-Normalized Margin Bounds for Neural Networks"
authors: [Behnam Neyshabur, Srinadh Bhojanapalli, Nathan Srebro]
year: 2018
venue: "International Conference on Learning Representations (ICLR 2018)"
arxiv: "1707.09564"
summary: A margin bound for feedforward ReLU networks derived from PAC-Bayes and a weight-perturbation lemma, in terms of the product of the spectral norms and the Frobenius norms of the layers.
review: draft
---

## What it shows

- Bounds the change in the output of a depth-$L$ ReLU network when each weight matrix is perturbed by a matrix whose spectral norm is at most a $1/L$ fraction of its own spectral norm: on inputs of norm at most $\varrho$, the change is at most the product of the spectral norms of the layers times the sum over the layers of the ratio of the perturbation norm to the weight norm, up to a constant and a factor $\varrho$ (Lemma 2, the perturbation bound).
- Combines that lemma with a PAC-Bayes margin bound (Lemma 1) to prove a generalization bound for every depth-$L$ feedforward ReLU network: with probability at least $1-\delta$ over a training set of size $n$, the classification error is at most the empirical margin risk plus a term that grows with the product of the squared spectral norms of the layers, the sum over the layers of the squared ratio of the Frobenius norm to the spectral norm, the square $\varrho^2$, the depth squared and the width, and falls with the squared margin and the sample size, up to logarithmic factors (Theorem 1). See [[A PAC-Bayes bound scales with the product of spectral norms over the margin]].
- Compares the bound with the spectrally-normalized bound of [[bartlett2017spectrally]] and with the VC bound: the two spectral bounds dominate in different regimes, roughly according to the sparsity of the weight matrices, and either can improve on the VC bound only when the weight matrices have some degenerate structure such as low rank, similar rows or sparsity (Section 3).

> [!notation]
> - $\varrho$ — the radius of the Euclidean ball that contains the inputs. The source writes `$B$` for it.
> - $\delta$ — the probability with which the bound may fail.

## Limits

- The bound is stated for every network with given weights and holds with high probability over the sample; the paper proves nothing about the networks that a training algorithm returns, and does not evaluate the bound numerically on trained networks.
- The bound carries a multiplicative dependence on the width through the Frobenius norms; the paper says that the later $(2,1)$-norm bound of [[bartlett2017spectrally]] is strictly better than this Frobenius-norm bound, and [[bartlett2017spectrally]] says that this bound never improves on its Theorem 1.1 and can be derived from it.
- The proof assumes the input domain is the Euclidean ball of radius $\varrho$ and fixes a Gaussian prior and perturbation, so the constants depend on that choice; the theorem is written with an asymptotic $O(\cdot)$.

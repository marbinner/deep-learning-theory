---
type: paper
title: "Implicit Regularization in Deep Matrix Factorization"
authors: [Sanjeev Arora, Nadav Cohen, Wei Hu, Yuping Luo]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1905.13655"
summary: Shows that the nuclear-norm result for shallow matrix factorization extends to any depth, argues from experiments that depth changes the implicit regularization towards lower rank, and derives the singular-value dynamics of gradient flow.
review: draft
---

## What it shows

- Theorem 2 extends the minimum nuclear norm result for commuting measurements from depth 2 to any depth $N \ge 3$: gradient flow on the factorization with vanishing identity initialization converges to a minimum nuclear norm solution when the limit exists and fits the measurements.
- Proposition 1 shows that in that setting the limit is not a local minimum of the Schatten-$p$ quasi-norm for any $0 < p < 1$, so no Schatten quasi-norm can be the implicit regularization of a deep factorization.
- Experiments on matrix completion (Figure 2) report that when the number of observed entries is too small for exact recovery, neither shallow nor deep factorizations minimize the nuclear norm; they lower the effective rank instead, and more strongly the deeper the factorization.
- Theorem 3 gives the dynamics of the signed singular values of the product matrix under gradient flow on a depth-$N$ factorization: each evolves with a factor $(\sigma_r^2)^{1-1/N}$, so small singular values are attenuated and large ones enhanced, more strongly as $N$ grows (Section 3.1: "an implicit regularization towards low rank, which intensifies with depth").
- Corollary 1: when the singular vectors of the product matrix are stationary, they align with the singular vectors of the gradient.

> [!notation]
> - $N$ — the depth of the factorization: the number of factors.
> - $r$ — the index of a singular value of the product matrix.

## Limits

The dynamical analysis is of gradient flow with balanced initialization and infinitesimal step size; the paper reports experiments with small step size and near-zero initialization as its practical counterpart. Theorem 2 needs commuting measurement matrices and assumes the limit exists and fits the data. The experiments that challenge the nuclear-norm view compare against the minimum nuclear norm solution on matrix completion tasks; the paper does not claim a general theorem that depth lowers the rank of the learned matrix.
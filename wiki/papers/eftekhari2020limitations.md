---
type: paper
title: "Limitations of Implicit Bias in Matrix Sensing: Initialization Rank Matters"
authors: [Armin Eftekhari, Konstantinos Zygalakis]
year: 2020
venue: "arXiv preprint arXiv:2008.12091"
arxiv: "2008.12091"
summary: Shows numerically and in part theoretically that the initialization rank limits the implicit bias of gradient flow in matrix sensing, with a capture theorem for low-rank initializations.
review: draft
---

## What it shows

- Example 1.1 and Figures 1–3: on a symmetric matrix sensing problem with a rank-$2$ positive semidefinite target in dimension $30$, gradient descent on the factorized squared error from initializations of equal Frobenius norm ($10^{-3}$, $1$ and $10^{3}$) reaches a smaller test error from a low-rank initialization than from a high-rank one; for the larger norms the high-rank initialization is not implicitly biased towards the planted matrix.
- Lemma C.1: for gradient flow on the factorized matrix sensing objective, the rank of the factor does not increase: $\operatorname{rank}(U(t)) \le \operatorname{rank}(U_0)$ for all $t \ge 0$.
- Theorem 3.2 (under Assumption 3.1): if the initialization is low-rank, has rank at least the effective rank of the planted matrix, lies in a capture neighborhood of the zero-training-error set, and the measurement operator satisfies the restricted injectivity property of order twice the initialization rank, then gradient flow converges to a limit whose product is infinitesimally close to the planted matrix.
- Theorem 1.2 specializes the result to generic Gaussian sensing operators and gives the sample count $k = \Omega(\operatorname{rank}(U_0) D \log D)$.
- Section 5 proposes an adaptive restart heuristic that lowers the initialization rank and norm when training converges too quickly.

> [!notation]
> - $D$ — the side length of the measured matrix and the factor in the symmetric parameterization.
> - $r$ — the number of columns of the factor.
> - $U(t)$ — the factor at time $t$, with the fitted matrix $U(t)U(t)^\top$.
> - $Z^\star$ — the planted positive semidefinite matrix.

## Limits

The theoretical result is a capture theorem: it requires the initialization to lie in a small neighborhood of the zero-training-error set, and it assumes the restricted injectivity and regularity conditions of Assumption 3.1. The authors describe Theorem 3.2 as primarily theoretical because the capture neighborhood is difficult to estimate in practice. The rank observation of Example 1.1 is numerical, on one fixed instance and three trials per initialization, and the source does not prove that two initializations of the same norm always select interpolants of different ranks.

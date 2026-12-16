---
type: paper
title: "Distributionally Robust Optimization and Generalization in Kernel Methods"
authors: [Matthew Staib, Stefanie Jegelka]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1905.10943"
summary: Studies distributionally robust optimization over maximum-mean-discrepancy balls, bounding the worst-case risk by the nominal risk plus the MMD radius times the RKHS norm of the loss and applying the bound to kernel ridge regression.
review: draft
---

## What it shows

- Defines the maximum mean discrepancy between distributions and its representation as the Hilbert-space distance between their kernel mean embeddings (Definition 2.1 and Fact 2.1).
- Studies DRO whose ambiguity set is an MMD ball of radius `epsilon` around an empirical or population distribution, Equation (5), and notes that an MMD ball can contain distributions with support different from the reference distribution (Section 1 and Section 3).
- Provides a high-probability MMD concentration bound of order `n^{-1/2}` when the kernel satisfies `k(x,x) <= M` (Lemma 3.1) and uses it to show that the population risk is bounded by the MMD-robust risk when the radius is chosen to contain the population distribution (Corollary 3.1).
- Proves that if the loss lies in the RKHS `H`, the supremum of `E_Q[ell_f]` over an MMD ball of radius `epsilon` around `P` is at most `E_P[ell_f] + epsilon ||ell_f||_H`, and that the same bound holds for the infimum over `f` (Theorem 3.1 and Corollary 3.2). The first inequality uses the mean-embedding relaxation of the distributional adversary.
- Applies the bound to Gaussian kernel ridge regression and proves a high-probability generalization bound matching the standard rate up to constants under norm bounds on `f`, `h`, `f^2` and `h^2` (Theorem 4.2 and Corollary 4.1).
- Gives a tractable empirical approximation to MMD DRO and shows it generalizes variance-based regularization (Section 5).
- Supplement: the authors also compare MMD DRO with Wasserstein and phi-divergence DRO, noting that a phi-divergence ball around an empirical distribution has the same finite support as the empirical distribution, while MMD balls need not (Section 1 and Section 2).

## Limits

- The main bound requires the loss `ell_f` to lie in the RKHS of the chosen kernel; the paper notes that for general losses this can be difficult to verify or only approximate for universal kernels (Section 3.1).
- The bound is an upper bound on the worst-case risk over probability distributions, obtained by relaxing the adversary to all mean embeddings in the Hilbert ball; equality holds for the relaxation, not necessarily for distributions (Theorem 3.1 and Corollary 3.2).
- The kernel ridge application uses a Gaussian kernel and norm bounds on functions and their squares; it is a generalization bound for that setting, not a claim about neural networks trained by gradient descent.
- The empirical method in Section 5 is an approximation, and the paper does not prove that its empirical objective matches the exact MMD DRO objective.

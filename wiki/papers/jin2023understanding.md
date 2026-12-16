---
type: paper
title: "Understanding Incremental Learning of Gradient Descent: A Fine-grained Analysis of Matrix Sensing"
authors: [Jikai Jin, Zhiyuan Li, Kaifeng Lyu, Simon S. Du, Jason D. Lee]
year: 2023
venue: "Proceedings of the 40th International Conference on Machine Learning, PMLR 202:15200-15238"
arxiv: "2301.11500"
summary: Proves that gradient descent with small initialization on matrix sensing under the restricted isometry property learns the best rank-s solutions in increasing order of rank.
review: draft
---

## What it shows

- Definition 1.1: the best rank-$s$ solution $Z_s^\star$ is the unique minimizer of the matrix sensing squared loss over positive semidefinite matrices of rank at most $s$.
- Assumptions 3.1–3.3: the measurement operator satisfies a restricted isometry property of order $2r_\star+1$ with a small constant, the initialization $\bar U$ has bounded alignment with the top singular subspaces of the target for every rank $s$, and the step size is sufficiently small.
- Theorem 4.1: with initialization $U_{\alpha,0} = \alpha \bar U$ and $\alpha \to 0$, gradient descent passes within $O(\alpha^{1/(M\kappa^2)})$ of the best rank-$s$ solution for each $s = 1, \dots, \min(\hat r, r_\star)$ in order, while the next singular value stays $o(1)$. Thus with over-parameterization $\hat r \ge r_\star$, it reaches the ground truth within the stated error at time $T_\alpha^{r_\star}$, and with exact or under-parameterization it visits the best low-rank solutions in sequence.
- Theorem 4.2: when $\hat r \le r_\star$, for sufficiently small $\alpha$ the iterates converge to the best rank-$\hat r$ solution $Z_{\hat r}^\star$.
- Section 6 experiments on Gaussian measurements with $D=50$, $r_\star=5$ and several initialization scales confirm the incremental rank learning and its disappearance at large initialization.

> [!notation]
> - $D$ — the side length of the matrix.
> - $Z$ — the fitted positive semidefinite matrix.
> - $U$ — the factor of the symmetric factorization $Z = UU^\top$.
> - $T_\alpha^s$ — the time at which the iterates approach the best rank-$s$ solution.
> - $\hat r$ — the number of columns of the factor $U$, the factorization dimension.
> - $r_\star$ — the rank of the ground-truth matrix.
> - $s$ — the rank index of the best rank-$s$ solution.
> - $Z_s^\star$ — the best rank-$s$ positive semidefinite solution of the matrix sensing loss.
> - $\alpha$ — the scale of the initialization.
> - $\bar U$ — the fixed direction of the initialization.
> - $\kappa$ — the condition measure of the ground truth's singular values.
> - $\delta$ — the restricted isometry constant.
> - $M$ — the universal constant in the exponent of the convergence bound.

## Limits

The theorem is for gradient descent with a sufficiently small step size and an initialization whose scale goes to zero, not for gradient flow from a fixed initialization of given norm. The alignment assumption on $\bar U$ (Assumption 3.2) is shown to hold with high probability for Gaussian initialization, and the restricted isometry constant must be very small ($\delta \le 10^{-12}\kappa^{-4.5}r_\star^{-1}$). The ground truth is positive semidefinite with distinct singular values.

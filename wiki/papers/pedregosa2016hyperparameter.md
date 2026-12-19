---
type: paper
title: "Hyperparameter Optimization with Approximate Gradient."
authors: ["Fabian Pedregosa"]
year: 2016
venue: "Proceedings of The 33rd International Conference on Machine Learning (ICML 2016), PMLR 48:737–746"
arxiv: "1602.02355"
summary: The Hoag algorithm updates continuous hyperparameters by projected gradient descent with an approximate hypergradient, and converges when the solver tolerances are summable.
review: draft
---

## What it shows

- Formulates hyperparameter optimization as a [[Bilevel problem]] in which the hyperparameters enter the inner objective and the outer objective is a validation loss evaluated at the inner solution (Section 1, problem (HO) and equation (1)), and derives the implicit-differentiation gradient formula from the first-order optimality condition of the inner problem (equation (2)).
- Proposes Hoag: each outer iteration solves the inner problem only to a tolerance, solves the linear system with the inner Hessian only to the same tolerance by conjugate gradients, forms the approximate hypergradient from the two inexact quantities and takes one projected gradient step on the hyperparameters (Algorithm 1), so that hyperparameters can be updated before the model parameters have converged.
- Proves that the error of the approximate hypergradient is of the order of the tolerance: the distance between the true gradient and the approximate one is bounded by a constant factor of the tolerance $\varepsilon_k$ for sufficiently large $k$ (Theorem 1).
- Proves that if the tolerances are summable, then the limit of the Hoag iterates satisfies the stationary-point condition for the outer objective, and that the gradient of the outer objective itself tends to zero when the iterates stay in the domain for sufficiently large $k$ (Theorem 2, as revised in the November 2022 update, which removed an earlier claim of convergence of the iterates themselves).
- Assumes throughout that the first derivatives of the outer objective and the second derivatives of the inner cost are Lipschitz, that the inner Hessian is invertible at the relevant points, and that the hyperparameter domain is convex and compact (conditions (A1)–(A3), Section 3).

> [!notation]
> - $\varepsilon$ — the tolerance of one outer iteration: the bound on the distance from the approximate inner solution to the true one, and on the residual of the linear system; the source writes it `\varepsilon_k` at iteration $k$.

## Limits

- The convergence result is for the limiting behavior of the iterates under summable tolerances; the paper gives no finite-iteration rate.
- The 2022 revision notes that the original proof of Theorem 2 wrongly claimed convergence of the hyperparameter iterates to a limit; the revised statement shows only convergence of the gradient mapping.
- The experiments use an adaptive step-size procedure for which the paper states no formal analysis.
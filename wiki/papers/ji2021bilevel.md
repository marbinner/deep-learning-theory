---
type: paper
title: "Bilevel Optimization: Convergence Analysis and Enhanced Design."
authors: ["Kaiyi Ji", "Junjie Yang", "Yingbin Liang"]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning (ICML 2021), PMLR 139:4882–4892"
arxiv: "2010.07962"
summary: Convergence rates and complexities of the two standard bilevel optimizers, ITD-BiO and AID-BiO, for the nonconvex-strongly-convex problem, plus a stochastic bilevel optimizer.
review: draft
---

## What it shows

- Studies the nonconvex-strongly-convex [[Bilevel problem]]: the lower-level objective is $\mu$-strongly convex in the inner variable and the total outer objective is nonconvex in the outer variable (Assumption 1), the goal being a stationary point of the outer objective at accuracy $\varepsilon$: the expected squared gradient norm at most $\varepsilon$ (Definition 1).
- Gives the two hypergradient estimates of the standard algorithms as special cases: AID-BiO estimates the hypergradient from a conjugate-gradient solve of the linear system with the inner Hessian, and ITD-BiO differentiates the inner gradient-descent steps by the chain rule (Propositions 1–2, Algorithm 1); both warm-start the inner loop and the conjugate-gradient solve from the previous outer iteration.
- Proves that AID-BiO reaches an $\varepsilon$-accurate stationary point with gradient complexity $O(\kappa^3 \varepsilon^{-1})$ for the outer objective and $O(\kappa^4 \varepsilon^{-1})$ for the inner one, Hessian-vector complexity $O(\kappa^{3.5} \varepsilon^{-1})$ and Jacobian-vector complexity $O(\kappa^3 \varepsilon^{-1})$, with $\kappa$ the condition number of the inner problem (Theorem 1), under Lipschitz gradients and Hessians of both objectives (Assumptions 2–3).
- Proves the corresponding bounds for ITD-BiO: gradient complexity $O(\kappa^3 \varepsilon^{-1})$ for the outer objective and $\tilde O(\kappa^4 \varepsilon^{-1})$ for the inner one, Jacobian- and Hessian-vector complexity $\tilde O(\kappa^4 \varepsilon^{-1})$, whose Jacobian- and Hessian-vector complexities are worse than AID-BiO's by the orders of $\kappa$ and $\kappa^{0.5}$ (Theorem 2).
- Proposes stocBiO, a stochastic bilevel optimizer that estimates the vector of the implicit-differentiation formula from a Neumann series with exponentially decaying batch sizes, and proves its gradient complexity $O(\kappa^5 \varepsilon^{-2})$ for the outer objective and $O(\kappa^9 \varepsilon^{-2})$ for the inner one under bounded gradient variance (Theorem 3, Assumption 4).
- Applies the algorithms to few-shot meta-learning on miniImageNet and to hyperparameter optimization, reporting the efficiency of stocBiO (Sections 5 and 6).

> [!notation]
> - $\kappa$ — the condition number of the inner problem: the ratio of the smoothness constant to the strong-convexity constant of the lower-level objective.
> - $\varepsilon$ — the accuracy of the stationary point: the bound on the expected squared norm of the gradient of the outer objective; the source writes it with the variant form of the Greek letter.
> - $\mu$ — the strong-convexity constant of the lower-level objective in the inner variable; the source writes it `\mu`. This wiki uses $\mu$ for the curvature lower bound of an objective.
> - $D$ — the number of inner gradient-descent steps of one outer iteration of the bilevel optimizers.
> - $N$ — the number of conjugate-gradient steps of one hypergradient estimate of AID-BiO.

## Limits

- The deterministic analyses assume the lower level is solved by plain gradient descent with strong convexity in the inner variable; the AID analysis allows a constant number of inner-loop steps chosen once, at $D\geq\Theta(\kappa)$ and $N\geq\Theta(\sqrt{\kappa})$, while the ITD analysis chooses $D\geq\Theta(\kappa\log\frac{1}{\varepsilon})$; the results are complexities to stationarity of the nonconvex outer objective, not convergence to a global optimum.
- The comparison of AID-BiO with ITD-BiO is in the paper's own complexity metrics (numbers of gradients, Jacobian- and Hessian-vector products), with the experiments of its Figure 2 as empirical support.
- The first version is of October 2020; the version read here is the latest arXiv version (August 2021), published at ICML 2021.
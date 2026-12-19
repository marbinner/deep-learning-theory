---
type: paper
title: "On the Iteration Complexity of Hypergradient Computation."
authors: ["Riccardo Grazzi", "Luca Franceschi", "Massimiliano Pontil", "Saverio Salzo"]
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning (ICML 2020), PMLR 119:3748–3758"
arxiv: "2006.16218"
summary: Non-asymptotic error bounds for the two standard hypergradient estimators of a bilevel problem, iterative differentiation and approximate implicit differentiation.
review: draft
---

## What it shows

- Studies a [[Bilevel problem]] in which the lower level is a fixed-point equation and the upper level minimizes an outer objective through the solution of the lower level (Section 2, problem (1)), covering both the general fixed-point form and the optimization form in which the lower level minimizes a loss (problem (2)).
- Writes the [[Hypergradient]] by the implicit function theorem: the derivative of the solution map is an inverse-Jacobian factor times the partial derivative of the update map, and the hypergradient adds the direct partial of the outer objective (equations (4)–(5), under the source's Assumption A).
- Proves an error bound for iterative differentiation (ITD): when the lower-level update map is a contraction with constant $q$ ([[The lower-level update map is a contraction]]) and the source's Assumptions A3–4 hold, the gradient of the upper objective evaluated at the $t$-th lower-level iterate converges to the true hypergradient at a rate of the form $(c_1 + c_2\, t / q + c_3)\, q^t$, with constants that depend on the outer variable (Theorem 2.1).
- Proves an error bound for approximate implicit differentiation (AID): under the source's Assumptions A1–4 and C1–3, the error of the AID estimate is bounded by a constant times the rate $\rho(t)$ at which the lower-level solve converges plus a constant times the rate $s(k)$ at which the linear system is solved (Theorem 2.2); with conjugate gradients for the linear system the second term decays as $\big(\frac{\sqrt{\kappa}-1}{\sqrt{\kappa}+1}\big)^k$ in the condition number $\kappa$ of the system (equation (17), the AID-CG paragraph of Section 2.2), and with the fixed-point solver of Assumption B the rate is $\sigma_\lambda(k) = q_\lambda^k$ (Theorem 2.3).
- Concludes from the two bounds that AID reaches a given accuracy with fewer lower-level iterations than ITD when the contraction is slow, and that ITD needs the whole lower-level trajectory in memory while AID needs only the last iterate (Section 2.3 discussion; the memory remark after the source's Assumption C).

> [!notation]
> - $q$ — the contraction constant of the lower-level update map, written with the outer variable as a subscript in the source.
> - $\kappa$ — the condition number of the linear system that the AID solve targets: the ratio of its smoothness to its strong convexity.
> - $\rho$ — the rate at which the lower-level iterates converge to the fixed point, a function of the iteration count $t$; the source writes it with a subscript on the outer variable.
> - $s$ — the rate at which the linear solver converges to its solution, a function of the solve count $k$; the source writes it with the Greek letter `sigma` and a subscript on the outer variable.
> - $c$ — a bound constant that depends on the outer variable; the source writes three of them, with subscripts, in Theorem 2.1.

## Limits

- The bounds are on the error of the hypergradient estimate at a fixed outer variable; they say nothing about the convergence of an outer optimizer that uses the estimates, and the paper leaves the combination of a hypergradient scheme with an outer algorithm as an open question (Section 2.3 and Conclusion).
- The contraction assumption restricts ITD to lower levels whose update map is a contraction; for gradient descent this means a strongly convex, smooth inner loss, and the constant $q = \frac{\kappa-1}{\kappa+1}$ degrades as the condition number grows.
- The constants in Theorems 2.1 and 2.2 depend on the outer variable through the Lipschitz constants of the update map and the outer objective, and the paper states the bounds for each outer variable separately, not uniformly over the domain.
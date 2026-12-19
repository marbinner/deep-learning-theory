---
type: result
summary: The error of the approximate-implicit-differentiation hypergradient is bounded by the product of a constant and the lower-level solve rate plus a constant and the linear-solver rate.
rigor: proved
kind: theorem
provenance: published
source: "[[grazzi2020iteration]]"
locator: "Theorem 2.2"
about: ["[[Bilevel optimization]]"]
assumes: ["[[The lower-level update map is a contraction]]"]
uses: ["[[Hypergradient]]"]
independent-of: [data, target, architecture, initialization, regime]
review: draft
---

In a [[Bilevel problem]] whose lower level is solved by any method with an explicit rate $\rho(t)$ and whose implicit linear system is solved by any method with an explicit rate $s(k)$, under the source's Assumptions A1–4 and C1–3, the error of the approximate-implicit-differentiation (AID) estimate $\widehat{\nabla} f(\nu)$ of the [[Hypergradient]] satisfies

$$\hat{\Delta} := \lVert \widehat{\nabla} f(\nu) - \nabla f(\nu) \rVert \leq \Big(c_1(\nu) + \frac{c_2(\nu)}{1-q}\Big)\, \rho(t) + c_3(\nu)\, s(k),$$

when the lower-level update map is a contraction with constant $q$ ([[The lower-level update map is a contraction]]), with $c_1(\nu)$, $c_2(\nu)$ and $c_3(\nu)$ the constants of [[The iterative-differentiation hypergradient converges geometrically in the contraction constant]]. The error is thus the sum of a term that follows the rate of the lower-level solve and a term that follows the rate of the linear solver, each multiplied by a constant; with conjugate gradients for the linear system the second rate is $\big(\frac{\sqrt{\kappa}-1}{\sqrt{\kappa}+1}\big)^k$ in the condition number $\kappa$ (the source's equation (17)).

> [!notation]
> - $\rho$ — the rate at which the lower-level iterates converge to the fixed point, a function of the iteration count $t$; the source writes it with a subscript on the outer variable.
> - $s$ — the rate at which the linear solver converges to its solution, a function of the solve count $k$; the source writes it with the Greek letter `sigma` and a subscript on the outer variable.
> - $\hat{\Delta}$ — the error of the AID estimate: the norm of the difference between the estimated and the true hypergradient.
> - $c$ — a bound constant that depends on the outer variable; the source writes three of them, with subscripts, in Theorem 2.1.

```quote
#### Theorem 2.2 . (AID bound) Suppose that Assumptions A134 and C1–3 hold. Let $\lambda\in\Lambda$, $t\in\mathbb{N}$, $k\in\mathbb{N}$. [...] Let $\hat{\nabla}f(\lambda)$ be defined as in Algorithm 2 and let $\hat{\Delta}=\lVert{\hat{\nabla}f(\lambda)-\nabla f(\lambda)}\rVert$. Then, $$\hat{\Delta}\leq\left(\eta_{2,\lambda}+\frac{\eta_{1,\lambda}L_{\Phi,\lambda}}{\mu_{\lambda}}+\frac{\nu_{2,\lambda}L_{E,\lambda}}{\mu_{\lambda}}+\frac{\nu_{1,\lambda}L_{\Phi,\lambda}L_{E,\lambda}}{\mu_{\lambda}^{2}}\right) \times D_{\lambda}\rho_{\lambda}(t)+\frac{L_{\Phi,\lambda}L_{E,\lambda}}{\mu_{\lambda}}\sigma_{\lambda}(k).$$ [...] Furthermore, if Assumption B holds, then $\mu_{\lambda}=1-q_{\lambda}$ and $$\hat{\Delta}\leq\Big(c_{1}(\lambda)+\frac{c_{2}(\lambda)}{1-q_{\lambda}}\Big)\rho_{\lambda}(t)+c_{3}(\lambda)\sigma_{\lambda}(k).$$
```

## Proof

The source proves Theorem 2.2 in Section 2.2: the error is split into the error of the linear solve at the exact lower-level solution and the error caused by evaluating at the inexact iterate $w_t(\lambda)$; the first is bounded by the solver rate $\sigma_\lambda(k)$ times the norm of the inverse of $I - \partial_1 \Phi$, and the second by the lower-level rate $\rho_\lambda(t)$ times the Lipschitz constants of Assumptions A3–4.

## Remarks

- This is the approximate-implicit-differentiation (AID) estimate: the implicit equation of the [[Hypergradient]] is solved approximately, as Hoag of [[pedregosa2016hyperparameter]] does with an inexact inner solve and an inexact conjugate-gradient solve, and as AID-BiO of [[ji2021bilevel]] does.
- The bound contrasts with the asymptotic convergence of [[pedregosa2016hyperparameter]], which gives no rate; the source's own conditions are its Assumptions A1–4 and C1–3 — C1 asking that $I - \partial_1 \Phi$ be invertible at every inner vector, which the contraction implies (Lemma 2.2) and the weaker Assumption A2 does not, and C2–3 the explicit rates of the two solvers — and the source notes that making Assumption C1, rather than the weaker Assumption A2, in force is what makes the non-asymptotic rate possible.
- The source's discussion (Section 2.3) compares the two families: with the same lower-level budget $k = t$ and a contractive map, the AID bound with a fixed-point solver is lower than the ITD bound of [[The iterative-differentiation hypergradient converges geometrically in the contraction constant]] because the geometric sum $\sum_{i=1}^{t} q^i$ is smaller than $t$; and conjugate gradients give AID a better asymptotic rate than a fixed-point solver when the inner loss is smooth and strongly convex.
- AID needs only the last lower-level iterate in memory, while ITD implemented by reverse-mode automatic differentiation needs the whole trajectory; the source states this as an advantage of AID.
- The bound holds at each outer variable separately, with constants that depend on it; it says nothing about the convergence of an outer algorithm that uses the estimates.
---
type: result
summary: When the loss is continuous and convex in the parameters and the model class and ambiguity set are convex and compact, a minimizer of the worst-case risk minimizes the expected loss under some distribution in the ambiguity set.
rigor: proved
kind: proposition
provenance: published
source: "[[sagawa2020distributionally]]"
locator: "Section 4, Proposition 1; Appendix A.1"
assumes: ["[[Convex and compact group DRO problem]]", "[[Group DRO (definition)]]"]
independent-of: [data, target, initialization, algorithm, regime]
about: ["[[Distributionally robust optimization]]"]
review: draft
---

Under [[Convex and compact group DRO problem|the convex and compact condition]], let $\theta^\star$ be a minimizer of the worst-case risk $\mathcal{R}(\theta)=\sup_{Q\in\mathcal{Q}}\mathbb{E}_{(x,y)\sim Q}[\ell(\theta;(x,y))]$ over the convex compact model class $\mathcal{M}$. Then there exists a distribution $Q^\star\in\mathcal{Q}$ such that

$$\theta^\star\in\arg\min_{\theta\in\mathcal{M}}\ \mathbb{E}_{(x,y)\sim Q^\star}[\ell(\theta;(x,y))].$$

Thus the robust minimizer is an ordinary risk minimizer under a single distribution in the ambiguity set. When $Q^\star$ has a density relative to a reference distribution $P$, the expectation under $Q^\star$ is a weighted expectation under $P$ with the density ratio as importance weights, so the robust solution is an importance-weighted risk minimizer for some weights.

```quote
#### Proposition 1 .

Suppose that the loss $\ell(\cdot;z)$ is continuous and convex for all $z$ in $\mathcal{Z}$,
and let the uncertainty set $\mathcal{Q}$ be a set of distributions supported on $\mathcal{Z}$.
Assume that $\mathcal{Q}$ and the model family $\Theta\subseteq\mathbb{R}^{d}$ are convex and compact,
and let $\theta^{*}\in\Theta$ be a minimizer of the worst-group objective $\mathcal{R}(\theta)$.
Then there exists a distribution $Q^{*}\in\mathcal{Q}$ such that $\theta^{*}\in\argmin_{\theta}\mathbb{E}_{z\sim Q^{*}}[\ell(\theta;z)]$.
```

## Proof

The source proves Proposition 1 in Appendix A.1. It considers the expected loss $\mathbb{E}_{(x,y)\sim Q}[\ell(\theta;(x,y))]$, which is continuous, convex in $\theta$ and linear in $Q$. Compactness gives minimizers over each variable, and the minimax equality gives a saddle point $(\theta^\star,Q^\star)$, hence $\theta^\star$ minimizes the expected loss under $Q^\star$. The proof applies the appropriate versions of Weierstrass' theorem and minimax duality as stated in Appendix A.1.

## Remarks

- The result is stated for a general convex compact set of distributions $\mathcal{Q}$ supported on the data space, which includes the group DRO uncertainty set of [[Group DRO (definition)]] when the groups are fixed and mixed by a simplex. For group DRO, $Q^\star$ is a mixture of the group distributions.
- The result guarantees that some distribution $Q^\star$ makes $\theta^\star$ a minimizer; it does not say that an arbitrary importance-weighting heuristic finds such weights, nor that every minimizer of every weighted risk is robust.
- The convexity and compactness conditions are essential for this argument. [[Importance weighting fails for group DRO with a nonconvex loss]] gives a two-point counterexample in which the worst-case minimizer is not a minimizer of any weighted average of the point losses.

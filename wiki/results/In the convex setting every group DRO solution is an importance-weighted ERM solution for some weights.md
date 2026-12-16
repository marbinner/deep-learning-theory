---
type: result
summary: "With a convex loss and a convex compact parameter set, every group DRO minimizer is an importance-weighted ERM minimizer for some weights; a two-point counterexample breaks this without convexity."
rigor: proved
kind: theorem
provenance: published
source: "[[sagawa2020distributionally]]"
locator: "Proposition 1 and Counterexample 1"
assumes: ["[[Convex loss in the parameters]]", "[[Groups given by label and spurious attribute]]"]
independent-of: [architecture, initialization, algorithm, regime]
models: []
architectures: []
shows: []
quantity: []
review: draft
---

Let the loss $\ell(\cdot; z)$ be continuous and convex for every $z$ in the data space, the uncertainty set $\mathcal{Q}$ a set of distributions supported on the data space, and the model family $\Theta \subseteq \mathbb{R}^d$ convex and compact. Then every minimizer $\theta^{\star}$ of the [[Worst-group risk]] $\mathcal{R}(\theta)$ is, for some $Q^{\star} \in \mathcal{Q}$, a minimizer of the importance-weighted expected loss $\mathbb{E}_{z \sim Q^{\star}}[\ell(\theta; z)]$ (Proposition 1): in the convex setting, every group DRO solution is an importance-weighted [[Empirical risk minimization]] solution for some weights. When the loss is not convex the equivalence breaks: on a two-point data distribution with a non-convex loss, the DRO solution attains worst-case loss $0.6$ while every weighted-loss minimizer attains worst-case loss $1.0$ (Counterexample 1), so in the non-convex setting there may be no choice of weights whose minimizer is robust, and even when such weights exist they depend on $\theta^{\star}$ and require solving the dual problem.

```quote
Suppose that the loss $\ell(\cdot;z)$ is continuous and convex for all $z$ in $\mathcal{Z}$, and let the uncertainty set $\mathcal{Q}$ be a set of distributions supported on $\mathcal{Z}$. Assume that $\mathcal{Q}$ and the model family $\Theta\subseteq\mathbb{R}^{d}$ are convex and compact, and let $\theta^{*}\in\Theta$ be a minimizer of the worst-group objective $\mathcal{R}(\theta)$. Then there exists a distribution $Q^{*}\in\mathcal{Q}$ such that $\theta^{*}\in\argmin_{\theta}\mathbb{E}_{z\sim Q^{*}}[\ell(\theta;z)].$ [...] Consider a uniform data distribution $P$ supported on two points $\mathcal{Z}=\{z_{1},z_{2}\}$, and let $\ell(\theta;z)$ be as in Figure 4, with $\Theta=[0,1]$. The DRO solution $\theta^{*}$ achieves a worst-case loss of $\mathcal{R}(\theta^{*})=0.6$. [...] The minimizer of the weighted loss $w_{1}\ell(\theta;z_{1})+w_{2}\ell(\theta;z_{2})$ is $\theta_{1}$, which only attains a worst-case loss of $\mathcal{R}(\theta^{*})=1.0$.
```

> [!notation]
> - $\mathcal{Q}$ — the uncertainty set: the set of distributions supported on the data space that the worst-case risk ranges over, as in [[Group distributionally robust optimization objective]].
> - $Q^{\star}$ — the distribution of the uncertainty set for which the DRO minimizer is an importance-weighted minimizer; the source ties it to the weights by `Q(z) ∝ w(z)P(z)`, with its own `w` for the weights.
> - $z$ — a data point of the source's general framework, $(x, y)$ with its group; the wiki's $(x, y)$.

## Proof

The source proves Proposition 1 in its Appendix A.1 by standard duality arguments: the worst-group objective is the supremum over $\mathcal{Q}$ of a linear functional of the loss, and strong duality for the convex problem gives a distribution $Q^{\star}$ in $\mathcal{Q}$ whose expected loss is minimized at $\theta^{\star}$. Counterexample 1 is the two-point construction of its Figure 4.

## Remarks

- The statement is about the objectives, not the optimization: it says the solution classes coincide, not that the weights can be found. The source notes that obtaining the weights requires solving the dual DRO problem, so reweighting is no easier to implement than group DRO even when it is possible.
- The counterexample is a non-convex loss on two points, not a trained network; the source's own experiments are non-convex, where it observes (Section 4) that upweighting by inverse group frequency does not yield uniformly low training losses across groups and fails on MultiNLI, consistent with the negative result.
- The convexity of $\Theta$ and compactness of $\mathcal{Q}$ are part of the hypothesis of Proposition 1; the note does not assume a regime condition on the number of parameters, which the source's proposition does not require.
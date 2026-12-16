---
type: assumption
summary: The loss is bounded in absolute value on a set of full probability under the reference distribution, with a finite bound.
axis: [objective, data]
source: "[[kuhn2025distributionally]]"
locator: "Section 8.1, Theorem 8.4"
review: draft
---

Let $P$ be the reference distribution in a phi-divergence ambiguity set. The loss of the model is bounded almost surely under $P$: there is a finite constant $C$ such that
$$\lvert\ell(\theta;(x,y))\rvert\le C\qquad\text{for }P\text{-almost every }(x,y).$$

```quote
If ${\mathcal{P}}$ is the restricted $\phi$-divergence ambiguity set (16), the entropy function $\phi$ satisfies Assumption 8.3 and the loss $\ell(Z)$ is $\hat{\mathbb{P}}$-almost surely bounded, then we have
```

> [!notation]
> - $P$ — a probability distribution on the data space.
> - $C$ — a finite upper bound on the absolute value of the loss outside a $P$-null set.

## Remarks

- The condition is stated inside Theorem 8.4 of [[kuhn2025distributionally]], together with the differentiability condition on the entropy function. It restricts both the loss (objective) and the reference distribution under which the bound holds (data).
- Almost-sure boundedness is weaker than a uniform bound on all examples; it allows the loss to be unbounded on a set of probability zero under $P$.
- For a bounded loss the variance $\operatorname{Var}_P[\ell]$ in [[Phi-divergence robustification equals variance regularization to leading order]] is finite, and the expansion of that result is stated under this condition.

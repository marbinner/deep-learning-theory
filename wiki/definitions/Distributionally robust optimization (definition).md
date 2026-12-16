---
type: definition
kind: procedure
aliases: [DRO (definition)]
summary: Minimizing the worst expected loss over an ambiguity set of probability distributions instead of the expected loss under a single reference distribution.
source: "[[kuhn2025distributionally]]"
locator: "Section 1, Equation (2)"
axis: objective
review: draft
---

**Distributionally robust optimization** (DRO) chooses a model $\theta$ from a model class $\mathcal{M}$ to minimize its worst expected loss over an ambiguity set $\mathcal{Q}$ of probability distributions on the data space $\mathcal{X}\times\mathcal{Y}$:

$$\min_{\theta\in\mathcal{M}}\ \sup_{Q\in\mathcal{Q}}\ \mathbb{E}_{(x,y)\sim Q}[\ell(\theta;(x,y))].$$

Here $\ell$ is the loss of the model $\theta$ on an example $(x,y)$, and $\mathcal{Q}$ is the family of distributions under which the loss is evaluated. The set $\mathcal{Q}$ may be a set of mixtures of groups, a ball around a reference distribution in a divergence or kernel metric, or a set constrained by moments; its choice says which shifts the model protects against. When $\mathcal{Q}$ contains the data distribution $P$ that generates the test data, the worst-case risk bounds the population risk under $P$.

```quote
While robust optimization reduces the informational and computational burden that plagues stochastic programs, its equal treatment of all parameter realizations within the uncertainty set and its exclusive focus on worst-case scenarios can make it overly conservative for practical applications. These concerns prompted researchers to study distributionally robust optimization problems of the form

$\displaystyle\inf_{x\in{\mathcal{X}}}\;\sup_{{\mathbb{P}}\in{\mathcal{P}}}\;{\mathbb{E}\hskip 0.43057pt}_{\mathbb{P}}\left[\ell(x,Z)\right],$

(2)

which model the uncertain problem parameters $Z$ as a random vector that is governed by some distribution ${\mathbb{P}}$ from within an ambiguity set ${\mathcal{P}}$, and where a decision is sought that performs best in view of its expected value under the worst distribution ${\mathbb{P}}\in{\mathcal{P}}$.
```

> [!notation]
> - $P$ — a probability distribution on the data space.
> - $Q$ — a probability distribution on the data space.
> - $\mathcal{Q}$ — the ambiguity set: the family of distributions under which the worst-case risk is taken.
> - $\mathcal{M}$ — the set of allowed models (parameter vectors $\theta$).

## Remarks

- The source of this definition writes the decision as `x \in \mathcal{X}` and the uncertain data as `Z`; this note writes the model parameters as $\theta$ and the example as $(x,y)$ to match the rest of the wiki.
- DRO interpolates between [[Empirical risk minimization|empirical risk minimization]], which is the case that the ambiguity set is a single reference distribution, and robust optimization, which takes the worst loss over a set of data points rather than over a set of distributions. The survey of [[kuhn2025distributionally]] presents the distinction and the history in Section 1.
- The ambiguity set is part of the objective, so a statement about a DRO problem holds under a condition on the `objective` part of the setup. The choice of the ambiguity set is not fixed by the definition itself.

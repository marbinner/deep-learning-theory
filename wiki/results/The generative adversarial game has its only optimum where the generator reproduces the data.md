---
type: result
summary: At the optimal discriminator the value of the game is minus log four plus twice the Jensen–Shannon divergence, and its minimum over generators is attained exactly when the generator's distribution is the data's.
rigor: proved
kind: theorem
provenance: published
source: "[[goodfellow2014generative]]"
locator: "Theorem 1"
assumes: ["[[Generative adversarial network (definition)]]", "[[Generative adversarial game (definition)]]", "[[The data and the generator have densities]]"]
uses: ["[[Jensen-Shannon divergence (definition)]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let a [[Generative adversarial network (definition)|generative adversarial network]] play the [[Generative adversarial game (definition)|generative adversarial game]], with the data and the generator having [[The data and the generator have densities|densities]], and write $V^\star(g) = \max_D V(g, D)$. Then for every generator

$$V^\star(g) = -\log 4 + 2\operatorname{JS}(\mathcal{D} \Vert \mathcal{G}),$$

and the minimum of $V^\star$ over generators is attained exactly at those whose distribution equals the data distribution, $\mathcal{G} = \mathcal{D}$, where $V^\star(g) = -\log 4$.

```quote
The global minimum of the virtual training criterion $C(G)$ is achieved if and only if $p_{g}=p_{\text{data}}$. At that point, $C(G)$ achieves the value $-\log 4$.
```

## Proof

In the source, Theorem 1. Its Eq. (5) writes the value at the optimal discriminator as $-\log 4$ plus the two Kullback–Leibler divergences from the data and from the generator to their average, which is twice the [[Jensen-Shannon divergence (definition)|Jensen–Shannon divergence]] (Eq. (6)); by [[Gibbs' inequality]] it is non-negative and vanishes only when the two distributions are equal.

## Remarks

- The source writes the value at the optimal discriminator as `C(G)` and the theorem for `p_g = p_data`; this note writes $V^\star(g)$, $\mathcal{G}$ and $\mathcal{D}$.
- The theorem is about the value with an optimal discriminator at each generator. It does not say that a trained pair reaches the optimum, and the source's convergence proposition adds the assumptions that the discriminator is optimal at every step and that each update improves the value (Proposition 2).
- The Jensen–Shannon divergence is the one of [[Jensen-Shannon divergence (definition)|this wiki's definition]], with the factor $1/2$; the source's `JSD` is the same quantity, as its Eq. (6) shows by carrying the factor $2$.
- The result is in the space of distributions. A generator parameterized by a finite network may not be able to represent $\mathcal{D}$, and then the minimum over its parameters is not $-\log 4$.

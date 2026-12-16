---
type: result
summary: The Kullback-Leibler divergence is at most the logarithm of one plus the chi-squared divergence, which is at most the chi-squared divergence itself.
rigor: proved
kind: theorem
provenance: published
source: "[[gibbs2002choosing]]"
locator: "Theorem 5"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Chi-squared divergence]]", "[[Kullback-Leibler divergence]]"]
about: ["[[Divergences between distributions]]"]
review: draft
---

Let $\mu$ and $\nu$ be probability distributions on a finite set $\mathcal{A}$. Their [[Kullback-Leibler divergence]] and [[Chi-squared divergence|chi-squared divergence]] satisfy

$$\operatorname{KL}(\mu \Vert \nu) \le \log\left(1 + \chi^{2}(\mu \Vert \nu)\right) \le \chi^{2}(\mu \Vert \nu).$$

```quote
#### Theorem 5 .

The relative entropy $d_{I}$ and the $\chi^{2}$-distance $d_{\chi^{2}}$
satisfy

(10)

$$d_{I}(\mu,\nu)\leq\log\left[1+d_{\chi^{2}}(\mu,\nu)\right].$$

In particular, $d_{I}(\mu,\nu)\leq d_{\chi^{2}}(\mu,\nu)$.
```


> [!notation]
> - $\mu$, $\nu$ — probability distributions on the finite set $\mathcal{A}$.

## Proof

In the source, by Jensen's inequality applied to the concavity of the logarithm, and by the identity that the chi-squared divergence equals the integral of the square of the first density divided by the second density, less one.

## Remarks

- The source writes `d_I` and `d_{\chi^2}`; here they are $\operatorname{KL}$ and $\chi^2$. The logarithm is natural, as throughout the wiki.
- The bound shows that the chi-squared divergence controls the Kullback-Leibler divergence.

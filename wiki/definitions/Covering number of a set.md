---
type: definition
kind: quantity
summary: The smallest number of balls of a given radius that cover a set, a measure of the size of the set at that scale.
source: "[[zhang2026empirical]]"
locator: "Section 3.2"
review: draft
---

Let $(A, \rho)$ be a pseudo-metric space and let $\mathcal{K} \subseteq A$. A finite set $\mathcal{N} \subseteq A$ is an **$\varepsilon$-net** of $\mathcal{K}$ if every point of $\mathcal{K}$ lies within distance $\varepsilon$ of some point of $\mathcal{N}$. The **covering number** $N(\mathcal{K}, \rho, \varepsilon)$ is the smallest cardinality of an $\varepsilon$-net of $\mathcal{K}$.

```quote
We build dudley totally from scratch. We start with $\epsilon$-nets: [...] We then define the covering number $N(\epsilon,s,d)$ as the minimal cardinality of an $\epsilon$-net:
```

> [!notation]
> - $A$ — the pseudo-metric space that contains the set.
> - $\rho$ — the distance of the pseudo-metric space: a function of two points of $A$.
> - $\mathcal{K}$ — the subset of $A$ that is covered.
> - $\varepsilon$ — the radius of the balls of the cover.
> - $N(\mathcal{K}, \rho, \varepsilon)$ — the covering number of $\mathcal{K}$ at radius $\varepsilon$.

## Remarks

- The source writes `s` for the set, `d` for the distance and `N(ε, s, d)` for the covering number. This wiki uses $\mathcal{K}$ for the set and $\rho$ for the distance, because $d$ is the input dimension.
- The centres of the balls lie in the space $A$ and not necessarily in the set $\mathcal{K}$. Some authors require them to lie in the set; this note follows the source and allows them anywhere in the space.
- The covering number is a quantity of a pseudo-metric space and a scale alone. No distribution, model or algorithm enters it.
- When no finite $\varepsilon$-net exists, the number is infinite. The source works in the extended natural numbers and returns that value; every set in this wiki is totally bounded, so the covering numbers that appear are finite.

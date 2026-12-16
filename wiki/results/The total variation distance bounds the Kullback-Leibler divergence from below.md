---
type: result
summary: For probability distributions on a finite set, twice the square of the total variation distance is at most the Kullback-Leibler divergence.
rigor: proved
kind: theorem
provenance: published
source: "[[gibbs2002choosing]]"
locator: "Section 3, Relative Entropy and Total Variation"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Total variation distance]]", "[[Kullback-Leibler divergence]]"]
about: ["[[Divergences between distributions]]"]
review: draft
---

Let $\mu$ and $\nu$ be probability distributions on a finite set $\mathcal{A}$. Then their [[Total variation distance]] and [[Kullback-Leibler divergence]] satisfy

$$2\,\operatorname{TV}(\mu,\nu)^{2} \le \operatorname{KL}(\mu \Vert \nu).$$

```quote
### Relative Entropy and Total Variation

For countable state spaces $\Omega$,

$$2\ \left(d_{TV}\right)^{2}\leq d_{I}.$$
```


> [!notation]
> - $\mu$, $\nu$ — probability distributions on the finite set $\mathcal{A}$.

## Proof

The source states the inequality in Section 3 and attributes it to earlier work; its reference list lists Kullback (1967), "A lower bound for discrimination in terms of variation". The inequality for countable state spaces is the source's, and the finite case is a special case of it.

## Remarks

- The source states the inequality for countable state spaces; the note states the finite case because the wiki's definition of the [[Kullback-Leibler divergence]] is on a finite set.
- The inequality bounds total variation by the square root of half the divergence. The source notes that small refinements are possible where the left side is replaced by a polynomial in the total variation distance with more terms.
- In the source's notation the total variation distance is `d_{TV}` and the relative entropy is `d_{I}`; here they are $\operatorname{TV}$ and $\operatorname{KL}$.

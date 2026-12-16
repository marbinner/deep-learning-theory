---
type: result
summary: The squared Hellinger distance is at most twice the total variation distance, total variation is at most the Hellinger distance, and squared Hellinger is at most the Kullback-Leibler divergence.
rigor: proved
kind: theorem
provenance: published
source: "[[gibbs2002choosing]]"
locator: "Section 3, The Hellinger and Total Variation metrics and Relative Entropy and the Hellinger distance"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Hellinger distance]]", "[[Total variation distance]]", "[[Kullback-Leibler divergence]]"]
about: ["[[Divergences between distributions]]"]
review: draft
---

Let $\mu$ and $\nu$ be probability distributions on a finite set $\mathcal{A}$. Their [[Hellinger distance]] $\mathrm{H}$, [[Total variation distance]] $\operatorname{TV}$ and [[Kullback-Leibler divergence]] $\operatorname{KL}$ satisfy

$$\frac{1}{2}\,\mathrm{H}(\mu,\nu)^{2} \le \operatorname{TV}(\mu,\nu) \le \mathrm{H}(\mu,\nu)$$

and

$$\mathrm{H}(\mu,\nu)^{2} \le \operatorname{KL}(\mu \Vert \nu).$$

```quote
### The Hellinger and Total Variation metrics

(8)

$$\frac{\left(d_{H}\right)^{2}}{2}\leq d_{TV}\leq d_{H}.$$

See ?.

[...]

### Relative Entropy and the Hellinger distance

$$\left(d_{H}\right)^{2}\leq d_{I}.$$

See ?.
```


> [!notation]
> - $\mu$, $\nu$ — probability distributions on the finite set $\mathcal{A}$.

## Proof

The source states both inequalities in Section 3 and refers to earlier work for their proofs.

## Remarks

- The first chain says that total variation and Hellinger distance generate the same topology: each is bounded by a power of the other, as the source notes after its Section 3. The second says that the divergence also bounds the squared Hellinger distance from above.
- The source writes the quantities `d_H`, `d_{TV}` and `d_{I}`; here they are $\mathrm{H}$, $\operatorname{TV}$ and $\operatorname{KL}$.
- The finite-set statement uses the wiki's definitions of the three quantities; the source's inequalities are stated for probability measures on a measurable space with the corresponding definitions.

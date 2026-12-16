---
type: result
summary: The total variation distance is at most half the square root of the chi-squared divergence, when the second distribution dominates the first or on a countable space.
rigor: proved
kind: theorem
provenance: published
source: "[[gibbs2002choosing]]"
locator: "Section 3, The chi-squared distance and Total Variation"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Chi-squared divergence]]", "[[Total variation distance]]"]
about: ["[[Divergences between distributions]]"]
review: draft
---

Let $\mu$ and $\nu$ be probability distributions on a countable set, or probability measures on a measurable space with $\mu$ absolutely continuous with respect to $\nu$. Then

$$\operatorname{TV}(\mu,\nu) \le \frac{1}{2} \sqrt{\chi^{2}(\mu \Vert \nu)},$$

where $\operatorname{TV}$ is the [[Total variation distance]] and $\chi^2$ the [[Chi-squared divergence]].

```quote
### The $\chi^{2}$-distance and Total Variation

For a countable state space $\Omega$,

$$d_{TV}(\mu,\nu)=\frac{1}{2}\sum_{\omega\in\Omega}\frac{|\mu(\omega)-\nu(\omega)|}{\sqrt{\nu(\omega)}}\sqrt{\nu(\omega)}\leq\frac{1}{2}\sqrt{d_{\chi^{2}}(\mu,\nu)}$$

where the inequality follows from Cauchy-Schwarz.
On a continuous state space, if $\mu$ is dominated by $\nu$ the
same relationship holds;
see ?.
```


> [!notation]
> - $\mu$, $\nu$ — probability distributions on the countable set, or probability measures on the measurable space.

## Proof

In the source, by the Cauchy-Schwarz inequality applied to the sum for a countable state space; for a continuous state space with $\mu$ dominated by $\nu$ the source states that the same relationship holds and refers to earlier work for the proof.

## Remarks

- The source writes the quantities `d_{TV}` and `d_{\chi^{2}}`; here they are $\operatorname{TV}$ and $\chi^2$.
- The dominance condition appears in the source's continuous case; on a countable space the formula is stated without it.

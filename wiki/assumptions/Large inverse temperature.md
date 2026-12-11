---
type: assumption
summary: "The inverse temperature of the self-attention is at least a constant that depends on the dimension, times the square of the number of tokens."
axis: architecture
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 5.1"
review: draft
---

The inverse temperature of the self-attention of the [[self-attention flow of tokens on the sphere]] satisfies

$$\beta \ge \Gamma(d) \, N^2$$

for a constant $\Gamma(d) > 0$ that depends only on the dimension $d$. The source does not give the value of $\Gamma(d)$. Under this condition the attention weights concentrate on the tokens nearest to each one, and the proof shows that every local maximum of the energy is global, which is a single cluster.

> [!notation]
> - $\Gamma(d)$ — the constant of the bound on the inverse temperature: it depends on the dimension and not on the number of tokens.

```quote
Fix $d,n\geq 2$. There exists a constant $C=C(d)>0$ depending only on $d$ such that whenever

$$\beta\geq Cn^{2},$$

the conclusion of Theorem 4.3 holds for both (SA) and (USA).
```

## Remarks

- The condition is on the architecture: the inverse temperature is a fixed number of the attention layer.
- It is the opposite extreme to [[Small inverse temperature]], and the two ranges do not meet. The source notes that the exponential rate of [[Tokens cluster at an exponential rate when there are at least as many dimensions as tokens]] degenerates as $\exp(-\beta)$, so the large inverse temperature range is the one in which the dynamics is slow and metastable.

---
type: assumption
summary: "The inverse temperature of the self-attention is at most a numerical constant divided by the number of tokens, so the attention weights are close to uniform."
axis: architecture
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 4.3"
review: draft
---

The inverse temperature of the self-attention of the [[self-attention flow of tokens on the sphere]] satisfies

$$\beta \le \frac{\kappa}{N}$$

for a numerical constant $\kappa > 0$ that does not depend on the dimension or on the number of tokens. The source does not give the value of $\kappa$. Under this condition the exponential weights of the attention are within a factor $O(\beta)$ of uniform, and the flow stays close to its value at zero inverse temperature for times short compared with $1/\beta$.

> [!notation]
> - $\kappa$ — the numerical constant of the bound on the inverse temperature: it does not depend on the dimension or on the number of tokens.

```quote
Fix $d,n\geq 2$. There exists a numerical constant $C>0$ such that whenever

$$\beta\leq Cn^{-1}$$

the following holds.
```

## Remarks

- The condition is on the architecture: the inverse temperature is a fixed number of the attention layer, and the bound ties it to the number of tokens.
- [[Zero inverse temperature]] implies it. The source proves the almost-every statement at $\beta = 0$ and sharpens it to this range by the gradient-flow structure of its Section 3.4; a Grönwall estimate on the difference of the two flows gives the weaker Theorem 4.2, in which the probability that an initial sequence clusters tends to one as $\beta \to 0$.
- The source also states that when $d = 2$ one can take $\beta \le 1$, and the statement of [[Tokens cluster to one point for a small inverse temperature]] records it.

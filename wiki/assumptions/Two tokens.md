---
type: assumption
axis: regime
summary: "The sequence consists of exactly two tokens."
source: "[[fedorov2026clustering]]"
locator: "Theorem 2"
review: draft
---

The number of tokens is fixed at $N = 2$. This is the regime in which the source proves an explicit two-token phase transition between convergence to a single cluster and convergence to an antipodal pair.

> [!notation]
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.

```quote
#### Theorem 2 .

Let $N=2$ and let the tokens follow (6).
Suppose that Assumption 2 holds. Then, $\mathbb{P}(A_{1})+\mathbb{P}(A_{2})=1$. Moreover, $\mathbb{P}(A_{1})>0$ and furthermore:
```

## Remarks

- The condition is on the regime: it fixes the number of tokens at two, not the distribution of the initial tokens or the weights.
- The source states that the explicit phase boundary is obtained for two tokens; for more than two tokens it reports numerical persistence of antipodal configurations and leaves stability open ([[fedorov2026clustering]]).

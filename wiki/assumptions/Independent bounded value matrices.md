---
type: assumption
axis: initialization
summary: "The value matrices of successive layers are independent, identically distributed, with independent zero-mean bounded entries of common variance."
source: "[[fedorov2026clustering]]"
locator: "Assumption 1"
review: draft
---

In the [[Diffusion-scaled residual token update with RMS normalization|diffusion-scaled residual token update with RMS normalization]], the value matrices $V^{(l)}$ of successive layers are independent and identically distributed, with independent entries having mean zero, a common variance $\varsigma^2 > 0$, and absolute value at most $M$ almost surely, where $M$ does not depend on the layer or on the entry indices. This condition covers standard uniform and truncated normal initializations.

> [!notation]
> - $V^{(l)}$ — the value matrix of layer $l$, a $d \times d$ matrix.
> - $\varsigma$ — the common standard deviation of every entry of each value matrix.
> - $M$ — the almost-sure bound on the absolute value of each entry, independent of the layer and the indices.

```quote
The matrices $\{V_{n}\}_{n\geqslant 1}\subset\mathbb{R}^{d\times d}$ are i.i.d. with
independent entries $\{v_{n}^{kl}\}_{k,l=1}^{d}$ satisfying

$$\mathbb{E}[v_{n}^{kl}]=0,\qquad\mathbb{E}\big[(v_{n}^{kl})^{2}\big]=\sigma^{2},\qquad|v_{n}^{kl}|\leq M\quad\text{a.s.}$$

for some constant $M>0$ independent of $n,k,l$.
```

## Remarks

- The condition is on the initialization: the value matrices are the random weights drawn independently at each layer, in contrast with a fixed or tied deterministic value matrix.
- The source notes that it is satisfied by standard uniform and truncated normal initializations ([[fedorov2026clustering]]).

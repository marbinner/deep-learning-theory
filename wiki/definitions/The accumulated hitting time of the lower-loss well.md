---
type: definition
kind: quantity
summary: The accumulated time at which the position of a run first crosses into the lower-loss region of a two-well objective, the random variable whose mean the escape-time bound measures.
source: "[[wang2026residence]]"
locator: "Section 4.3, Example 2 and Corollary 4"
review: draft
---

For a run of [[AdamW]] on a two-well training objective with a local minimum at the start, a barrier and a deeper minimum beyond it, the **accumulated hitting time of the lower-loss well** is the accumulated time at which the position first crosses into the region of lower loss beyond the barrier: with $\tau_{\mathrm{hit}}$ the first step index at which the position exceeds the threshold that separates the two wells,

$$T_{\mathrm{hit}}^\eta = \eta\, \tau_{\mathrm{hit}},$$

the product of the step size and that index. Corollary 4 of the source bounds its expectation between two exponentials of the inverse step size.

```quote
For each fixed sufficiently small $\lambda>0$ and every sufficiently
small $\eta>0$, define the first hitting index by

$$\tau_{\rm hit}:=\inf\{n\geq 1:x_{n}>2\}\qquad\text{and}\qquad\mathbb{P}(\tau_{\rm hit}<\infty)=1.$$

(19)
```

> [!notation]
> - $\tau_{\mathrm{hit}}$ — the first hitting index: the first step at which the position of the run exceeds the threshold that separates the two wells.
> - $T_{\mathrm{hit}}^\eta$ — the accumulated hitting time: the step size times the first hitting index, the time axis on which the mean is exponential in the inverse step size.

## Remarks

- The definition is tied to the two-well model of the source: the objective with a local minimum at the start, a barrier and a deeper minimum beyond it, a two-point sampled gradient, and the threshold beyond which the loss falls below its value at the start ([[wang2026residence]], Example 2).
- The quantity is a random variable: the source proves that it is almost surely finite at every fixed sufficiently small step size and that its mean grows like the exponential of the inverse step size between two constants ([[wang2026residence]], Example 2 and Corollary 4).
- The mean is in accumulated time, not in steps: the number of steps to cross grows like the exponential of the inverse step size divided by the step size.
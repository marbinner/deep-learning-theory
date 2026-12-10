---
type: assumption
summary: Every input is drawn independently and uniformly from the Boolean cube with entries plus one or minus one.
axis: data
source: "[[abbe2019provable]]"
locator: "Section 1.1"
review: draft
---

Each input is drawn independently and uniformly from $\{+1,-1\}^d$, so every one of the $2^d$ inputs has probability $2^{-d}$ and no coordinate carries more information than another.

```quote
Nature picks $S$ uniformly at random in $2^{[n]}$, and with access to $\mathcal{F}$ but not to $S$, the problem is to run a descent algorithm for a polynomial number of steps $t$ (in $n$) to obtain $w^{(t)}$ (e.g., coordinate, gradient or stochastic gradient descent using labeled samples $(X_{i},P_{S}(X_{i}))$ where the $X_{i}$'s are independently and uniformly drawn in $\{+1,-1\}^{n}$).
```

## Remarks

- The source writes the input dimension as `n`; this wiki writes it $d$.
- The uniform cube is the hardest case for a parity: every input has the same weight, so no coordinate is more likely to be probed than another, and the target's value on one input says nothing about its value on another.

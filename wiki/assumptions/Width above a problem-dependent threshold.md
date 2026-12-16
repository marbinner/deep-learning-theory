---
type: assumption
summary: The hidden width m exceeds a threshold M that depends on the chosen failure probability, the learning-rate scale and the fixed conditions 1-4.
axis: regime
source: "[[lucas2021analyzing]]"
locator: "Theorem 8, Appendix D.1"
review: draft
---

There exists a threshold $M \in \mathbb{N}$, depending on the chosen failure probability, learning-rate scale and fixed conditions, such that the hidden width satisfies $m > M$.

```quote
For all $\delta>0$ and $\eta_{0}<\eta_{\textrm{critical}}$, there exists $M\in\mathbb{N}$ such that for every $m>M$, with probability at least $1-\delta$ over random initialization, gradient descent with learning rate $\eta=\eta_{0}/m$ satisfies,
```

> [!notation]
> - $M$ — the width threshold above which the guarantee holds.

## Remarks

- This is the regime condition of [[lucas2021analyzing]], Theorem 8: the statement is asymptotic in the width, and $M$ depends on the chosen failure probability, learning-rate scale and the four fixed conditions.

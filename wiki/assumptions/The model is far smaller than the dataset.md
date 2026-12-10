---
type: assumption
aliases: [Dataset much larger than the model]
summary: The number of training examples is much larger than the number of parameters of the model, and the number of examples is large.
axis: regime
source: "[[bahri2024explaining]]"
locator: "Section 2.3.2"
review: draft
---

The number $n$ of training examples is much larger than the number $p$ of parameters of the model, and $n$ is large: $1 \ll n \ll p$. The source writes this as `1\ll D\ll P`.

```quote
We now would like to analyze the scaling behavior of our linear model in the resolution-limited regimes, that is the scaling with $P$ when $1\ll P\ll D$ and the scaling with $D$ when $1\ll D\ll P$.
```

## Remarks

- This is the regime in which the source states its bound on the resolution-limited scaling with model size: the model is pinned at as many points as it has parameters, drawn from an arbitrarily large training set, and the parameter count is what limits the loss.
- It implies [[More samples than parameters]], which says only that $n > p$.
- The regime in which the two sizes are comparable is [[Proportional asymptotics]].

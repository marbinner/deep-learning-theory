---
type: assumption
aliases: [Dataset much smaller than the model]
summary: The number of training examples is much smaller than the number of parameters of the model, and the number of examples is large.
axis: regime
source: "[[bahri2024explaining]]"
locator: "Section 2.2.1"
review: draft
---

The number $n$ of training examples is much smaller than the number $p$ of parameters of the model, and $n$ is large: $p \gg n \gg 1$. The source writes this as `P\gg D\gg 1`.

```quote
Consider the double limit of an overparameterized model with large training set size, $P\gg D\gg 1$.
```

## Remarks

- This is the regime in which the source states its bound on the resolution-limited scaling with dataset size: the model interpolates the training data, and the dataset size is what limits the loss.
- It implies [[More parameters than samples]], which says only that $p > n$.
- The regime in which the two sizes are comparable is [[Proportional asymptotics]].

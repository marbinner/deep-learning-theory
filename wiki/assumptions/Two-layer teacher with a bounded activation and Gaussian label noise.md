---
type: assumption
summary: "The label is the average of a bounded function of the projections of the input on a few fixed vectors, plus Gaussian noise."
axis: target
source: "[[arnaboldi2023highdimensional]]"
locator: "Eq. (5) and Assumption A2, Section 2"
models: ["[[Teacher-student setup]]"]
review: draft
---

The labels come from a teacher network with $M$ units,

$$y = \frac1M \sum_{i=1}^{M} g(x^\top w_i^\star) + \sigma \xi, \qquad \xi \sim \mathcal{N}(0, 1),$$

with fixed weight vectors $w_1^\star, \dots, w_M^\star \in \mathbb{R}^d$ that are linearly independent, and a bounded function $g$.

```quote
In other words, the target function $f_{\Theta^{\star}}$ is itself a two-layers neural network with parameters $\Theta^{\star}=(\bm{a}^{\star},\mathrm{W}^{\star})\in\mathbb{R}^{k(d+1)}$ and activation $\sigma^{\star}$.
```

> [!notation]
> - $M$ — the number of units of the teacher.
> - $w_i^\star$ — the weight vector of teacher unit $i$.
> - $g$ — the activation of the teacher.
> - $\xi$ — the standard normal label noise.

## Remarks

- The source allows output weights of the teacher and then sets them to one, to keep the formulas short.
- [[Teacher-student regression on Gaussian inputs]] is the same kind of target with a sum in place of the average.

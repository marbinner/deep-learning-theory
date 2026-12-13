---
type: assumption
summary: A network with one hidden layer whose width is at most the number of training examples.
axis: architecture
source: "[[nguyen2021note]]"
locator: "Theorem 4.1"
review: draft
---

The network has one hidden layer, $f(x) = W^{(2)} \varphi(W^{(1)} x + b^{(1)})$, and its width $m$ is at most the number $n$ of training examples.

```quote
Consider a two-layer network where the width of the hidden layer satisifes $n_{1}\leq N.$
```

## Remarks

The source writes the width as `n_1` and the number of training examples as `N`; this wiki writes $m$ and $n$. The source's two-layer network has no bias on its output layer.

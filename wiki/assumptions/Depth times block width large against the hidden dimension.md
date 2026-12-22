---
type: assumption
summary: The total number of neurons of a residual network, its depth times its block width, is at least a constant times the dimension of the hidden state, up to a logarithm, with no condition on the block width alone.
axis: regime
source: "[[chaintron2026infinite]]"
locator: "Section 1.1, Shape scaling; Section 3.2, Theorem 1"
review: draft
---

The depth $L$ is at least a constant, and the product $Lm$ of the depth and of the width $m$ of one residual block is at least a constant times $D+\Lambda$, where $D$ is the dimension of the hidden state and $\Lambda$ is the logarithm of a power of the sizes over the allowed failure probability. The block width $m$ has no lower bound of its own: blocks with one neuron are allowed.

> [!notation]
> - $D$ — the dimension of the hidden state of the residual network.
> - $\Lambda$ — a logarithmic term, of order $\log(L^2m/\delta)$.
> - $\delta$ — the failure probability that the statement allows.

```quote
The shape satisfies $D\ll LM$ (up to logarithmic factors, ignored in this introduction). This covers the standard practice of using $D\propto M$ and $L\to\infty$.
```

## Remarks

- The source writes the block width as `M`. The usual choice in practice, a block width proportional to the hidden dimension with a growing depth, is inside the condition.
- The error bounds under this condition vanish only if $D/(Lm)$ tends to zero faster than a power of $\Lambda$ grows.
- At the boundary, where $D$ is proportional to $Lm$, the source expects another limit without a simple description as gradient descent (Section 5).

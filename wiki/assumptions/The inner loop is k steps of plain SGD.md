---
type: assumption
summary: The inner loop of the meta-learned update is k steps of plain SGD with a fixed step size, not Adam or another optimizer.
axis: algorithm
source: "[[nichol2018first]]"
locator: "Section 5.1"
review: draft
---

The inner loop is $k$ steps of plain stochastic gradient descent with a fixed step size $\alpha$ on the minibatch losses; the expansions are written for SGD, not for Adam or another optimizer.

```quote
Recalling our gradient expressions, we get the following expressions for the meta-gradients, for SGD with $k=2$:
```

> [!notation]
> - $\alpha$ — the step size of the inner loop, the gradient step on one task.

## Remarks

- The source notes that with Adam the gradients are rescaled elementwise, but that this does not change the conclusions ([[nichol2018first]], Section 2); the expansions above are nevertheless stated for SGD.
- The number of steps $k$ and the step size $\alpha$ are free: the expansions hold for every $k \ge 2$ and every small $\alpha$ (the Taylor approximation holds only for small $\alpha k$).
- The condition restricts how the parameters are found — the optimizer of the inner loop — and says nothing about what the loop runs on; the companion condition [[A task gives a sequence of minibatch losses]] restricts the data part.

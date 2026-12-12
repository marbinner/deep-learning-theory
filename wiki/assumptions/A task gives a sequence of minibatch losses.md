---
type: assumption
summary: Each task gives a sequence of minibatch losses rather than a train set and a test set, and the inner loop runs plain gradient descent on them.
axis: data
source: "[[nichol2018first]]"
locator: "Section 5.1"
review: draft
---

Each task gives a sequence of $k$ loss functions $L_1, L_2, \dots, L_k$ rather than a train set and a test set — the source's example is the classification loss on different minibatches — and the inner loop is $k$ steps of plain gradient descent on these losses.

```quote
Unlike in the discussion and analysis of MAML, we won't consider a training set and test set from each task; instead, we'll just assume that each task gives us a sequence of $k$ loss functions $L_{1},L_{2},\dots,L_{k}$; for example, classification loss on different minibatches.
```

## Remarks

- The condition restricts the data part of the setup: what one task contributes to the meta-gradient is a sequence of minibatch losses, not a support and a query set.
- The source also takes the inner loop to be plain gradient descent (SGD) in these expressions; it notes that with Adam the gradients are rescaled elementwise, which it says does not change the conclusions ([[nichol2018first]], Section 3). The result that holds under this condition states the optimizer in its text.
- The condition is stated at the start of Section 5.1, just before the definitions the derivations use.

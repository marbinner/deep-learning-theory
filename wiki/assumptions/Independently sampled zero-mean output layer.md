---
type: assumption
summary: The weights of the output layer are drawn independently of every other parameter, with mean zero, and the rest of the network does not use them.
axis: initialization
source: "[[yang2020tensor]]"
locator: "Condition 1"
review: draft
---

The output layer of the network is sampled independently of every other parameter, with mean zero, and it is not used anywhere in the interior of the network. If the output is $v^\top x$ for an output weight vector $v$, then $x$ does not depend on $v$.

```quote
is sampled independently and with zero mean from all other parameters and is not used anywhere else in the interior of the [...] i.e. if the output weight is $v$ and the output is $v^{\top}x$, then $x$ does not depend on $v$.
```

> [!notation]
> - $v$ — the weight vector of the output layer, an input G-var used only in the output.

## Remarks

- The source calls this the Simple GIA Check. It says that the condition implies the gradient independence assumption, that a weight matrix in backpropagation may be treated as independent of the same matrix in the forward pass (Section 5).
- The condition is needed: the source gives a program in which it fails and the limit computed under gradient independence is wrong (Section 6.3, Remark 7.4).
- The condition is on the initialization of one layer, not on the architecture, although which layer is the output layer is part of the architecture.

---
type: assumption
axis: regime
summary: The model size is chosen in advance, and the compute budget is split between the number of training tokens and the bit precision of the run.
source: "[[kumar2024scaling]]"
locator: "Section 4.3.3"
implies: ["[[A fixed training compute budget]]"]
review: draft
---

The number of parameters $p$ is fixed in advance, as when a family of models of several sizes is trained on similar data, and the fixed compute budget is spent on the number of tokens $n$ and the common bit precision $P$ of the run, which are chosen together. Under the cost model of [[A fixed training compute budget]] this leaves one free variable, the precision, once the budget and the model size are given.

```quote
A common use case in practice is to train a suite of models of various sizes on similar data. [...] In this setting, $N$ is fixed in advance and only $D,P$ are jointly optimized.
```

> [!notation]
> - $P$ — the common bit precision of the weights, the activations and the key-value cache of a training run.

## Remarks

- The source gives the Llama-3 and Gemma-2 families as examples of suites of models of several sizes trained on similar data (Section 4.3.3).
- The condition keeps the cost of a forward pass, which is proportional to $p P$, in view: the source notes that a model of twice the parameters at half the precision has the same cost per forward pass and a higher effective parameter count, so it reaches a lower loss on the same data at the same training and inference cost (Section 4.3.3).
- Every setup that meets this condition meets [[A fixed training compute budget]]: the budget is fixed here too, and only the split is more constrained.

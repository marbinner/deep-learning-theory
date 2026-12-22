---
type: assumption
summary: "Training makes a constant number of passes over the training sample while the sample size and the dimension go to infinity."
axis: regime
source: "[[fan2026highdimensional]]"
locator: "Section 2.1, Theorem 2.7"
review: draft
---

The sample size and the input dimension go to infinity, and training stops after a number of epochs $T$ that does not depend on them. With $B$ examples in a batch this is a number of steps of order $n/B$, so an example is drawn $T$ times on average.

```quote
Our results will characterize the training dynamics over a fixed number of epochs not depending on $n,d$.
```

> [!notation]
> - $T$ — the time horizon: the number of epochs, held fixed as the sample and the dimension grow.

## Remarks

- The number of steps goes to infinity with the sample size when the batch is smaller than the sample. The number of times that each example is used stays bounded.

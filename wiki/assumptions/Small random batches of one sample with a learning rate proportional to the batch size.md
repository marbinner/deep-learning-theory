---
type: assumption
aliases: [Multi-pass SGD with sublinear batches]
summary: "Every step draws a uniformly random batch from the same training sample, the batch grows like a power of the sample size below one, and so does the learning rate."
axis: algorithm
source: "[[fan2026highdimensional]]"
locator: "Section 2.1, Assumption 2.1"
uses: ["[[Stochastic gradient descent (definition)]]"]
review: draft
---

One training sample of $n$ examples is drawn once. Every step draws a batch of $B$ of these examples uniformly at random, independently of the earlier batches. As $n$ grows, there is an exponent $\alpha \in [0, 1)$ such that $B/n^\alpha$ tends to a positive constant $\bar B$, and the learning rate divided by $n^\alpha$ tends to a Lipschitz function $\bar\eta$ of the time counted in epochs.

```quote
There exist constants $\alpha\in[0,1)$, $\bar{\kappa}>0$, and a Lipschitz-continuous learning rate schedule $\{\bar{\eta}^{t}\}_{t\geq 0}$ not depending on $n,d$, such that over each fixed time horizon $T>0$,
```

> [!notation]
> - $\alpha$ — the exponent of the batch size: a batch has about $\bar B n^\alpha$ examples.
> - $\bar B$ — the limit of the batch size divided by $n^\alpha$.
> - $\bar\eta$ — the limit of the learning rate divided by $n^\alpha$, a function of the time in epochs.

## Remarks

- The exponent $\alpha = 0$ is a batch of constant size, for example one example for each step.
- The learning rate is large because the source normalizes the inputs to a norm of order one and divides the gradient by the batch size. At this scale the mean and the variance of the change of one weight during an epoch are both of order one (Section 2.1).
- The source writes the batch size as `κ`.

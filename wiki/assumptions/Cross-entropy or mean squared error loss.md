---
type: assumption
summary: The training loss is either the cross-entropy loss or the mean squared error loss.
axis: objective
source: "[[sukenik2025neural]]"
locator: "Corollary 4.5"
review: draft
---

The training loss $\mathcal{L}$ is either the [[Cross-entropy loss|cross-entropy loss]] or the [[Mean squared error|mean squared error]] loss.

```quote
#### Corollary 4.5 .

Let the architecture be $L$-RN1 or $L$-Tx1 for x $\in\{1,2\}$. Assume the training data $(X,Y)$ satisfies Assumption 4.4 and all the assumptions of Theorem 4.3. Using CE or MSE loss, all global optima of the optimization problem (7) exhibit approximate neural collapse which gets tighter as $L$ increases.
```

## Remarks

- The source uses `CE` and `MSE` for the two losses and states the result for both in the same corollary.
- In the source's notation the mean squared error is taken with a factor $\frac12$ and the cross-entropy on softmax outputs; both conventions are those of the linked notes.

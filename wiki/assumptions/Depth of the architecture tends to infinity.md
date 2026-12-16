---
type: assumption
summary: The number of blocks of the residual network or transformer tends to infinity.
axis: regime
source: "[[sukenik2025neural]]"
locator: "Corollary 4.5 and Corollary 4.7"
review: draft
---

The depth $L$, the number of blocks of the residual network or transformer, tends to infinity; the inner dimensions remain at least the minimum values required by the source's theorems.

```quote
#### Corollary 4.5 .

Let the architecture be $L$-RN1 or $L$-Tx1 for x $\in\{1,2\}$. Assume the training data $(X,Y)$ satisfies Assumption 4.4 and all the assumptions of Theorem 4.3. Using CE or MSE loss, all global optima of the optimization problem (7) exhibit approximate neural collapse which gets tighter as $L$ increases.
```


## Remarks

- The source states its results asymptotically as the number of blocks goes to infinity; the experiments at finite depths are separate observations.
- The assumption is about depth alone. Which regularization strength is used is a condition on the objective.

---
type: assumption
summary: The batch size is much smaller than the number of training examples, so that the noise scale is approximately the learning rate times the examples over the batch size.
axis: regime
source: "[[smith2018decay]]"
locator: "Section 2"
review: draft
---

The batch size $B$ is much smaller than the number $n$ of training examples, $B \ll n$. Under this condition the noise scale of the SGD trajectory is approximately the learning rate times the number of examples over the batch size; the variance of the batch gradient falls as one over the batch size ([[mccandlish2018empirical]], Section 2.2).

```quote
Usually $B\ll N$, and so we may approximate $g\approx\epsilon N/B$. When we decay the learning rate, the noise scale falls, enabling us to converge to the minimum of the cost function (this is the origin of equation 2 above). However we can achieve the same reduction in noise scale at constant learning rate by increasing the batch size.
```

## Remarks

- The same condition is stated by the other papers on batch-size scaling, in their own letters: the source of the [[Gradient noise scale|gradient noise scale]] notes that batches drawn without replacement from a training set give a variance that scales like one over the batch size minus one over the set size ([[mccandlish2018empirical]], Section 2.2), and the derivation of the square-root rule states it for a batch much smaller than the training set ([[hoffer2017train]], Section 4).
- The condition is what fails when the batch approaches the training set: the noise scale of the trajectory tends to zero as the batch size tends to the number of examples, so a batch as large as the sample has no noise left to reduce.

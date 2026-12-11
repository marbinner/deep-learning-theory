---
type: assumption
summary: Each per-sample gradient is fixed and does not depend on the mini-batch it is drawn with, which excludes batch normalization.
axis: architecture
source: "[[hoffer2017train]]"
locator: "Section 4"
review: draft
---

Each per-sample gradient does not depend on the mini-batch it is drawn with, so that the gradient on a batch is the average of fixed per-example gradients. This excludes batch normalization, which makes the gradient of one example depend on the other examples in its batch.

```quote
Lastly, note that in our discussion above (and the derivations provided in appendix section A) we assumed each per-sample gradient $\mathbf{g}_{n}$ does not depend on the selected mini-batch. However, this ignores the influence of batch normalization.
```

## Remarks

- The source states the condition after its derivation and names batch normalization as what violates it; it treats ghost batch normalization in the next subsection, where the statistics are taken on small virtual batches.
- Other kinds of noise — dropout, [[DropConnect|dropconnect]] and label noise — change the structure of the covariance rather than only its scale, so the source does not find that they help at large batch sizes (Section 4).

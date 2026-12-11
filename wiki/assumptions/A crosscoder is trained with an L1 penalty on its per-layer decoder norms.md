---
type: assumption
summary: A crosscoder is trained on the sum over its layers of the squared reconstruction error, plus a sparsity penalty that weights each feature's activation by the sum over the layers of its decoder norm there.
axis: objective
source: "[[Lindsey et al. 2024]]"
locator: "Section 2, the loss"
review: draft
---

A [[Crosscoder]] is trained on the sum over the layers it reads of the squared error between its reconstruction and the layer's activation, plus a sparsity penalty that multiplies each feature's activation by the sum over those layers of the L2 norm of its decoder vector at that layer. The coefficient of the penalty is fixed rather than swept, and the source uses this L1-of-norms version in all of its experiments rather than the L2-of-norms version, which it compares with in Section 2.

```quote
That is, we weight the L1 regularization penalty by the L1 norm of the per-layer decoder weight norms
```

## Remarks

- The source gives two reasons for the L1-of-norms version: the loss of a crosscoder is then comparable to the sum of the losses of per-layer sparse autoencoders, and the L2-of-norms version gives a crosscoder a bonus for spreading a feature across layers. It reports that the L1 version exposes model-specific features in its model-diffing experiment while the L2 version finds only shared ones.
- The source does not report the value of the coefficient or how it was chosen: the condition records the form of the objective, not that choice.

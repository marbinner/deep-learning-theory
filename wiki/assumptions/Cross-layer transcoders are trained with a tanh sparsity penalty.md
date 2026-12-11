---
type: assumption
summary: A cross-layer transcoder is trained on the squared error of its reconstruction of the MLP outputs plus a sparsity penalty, a sum of tangents of each feature's activation times the norm of all its decoder vectors.
axis: objective
source: "[[Ameisen et al. 2025]]"
locator: "CLT Implementation Details, ML details"
review: draft
---

A [[Cross-layer transcoder]] is trained by minimizing the sum over layers of the squared error between its reconstruction and the output of the MLP, plus a sparsity penalty with an overall coefficient: the sum over layers and features of the hyperbolic tangent of a second coefficient times the feature's activation times the norm of the concatenation of all its decoder vectors.

```quote
We train our cross-layer transcoder using a combination of mean-squared error reconstruction loss on MLP outputs and a Tanh sparsity penalty. Our features use the JumpReLU nonlinearity.
```

## Remarks

- The source writes `W_{dec, i}^{\ell}` for the concatenation of all decoder vectors of feature `i`, so the norm in the penalty is taken over all layers at once, not over one layer's decoder vector.
- The source schedules the coefficient of the penalty to ramp up linearly from zero over the whole run, and uses a further pre-activation loss in its runs on Claude 3.5 Haiku only.
- The reconstruction target is the MLP output, not the residual stream, and each layer's activations and MLP outputs are normalized separately before they are used as inputs and targets.

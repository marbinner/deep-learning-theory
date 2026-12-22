---
type: assumption
summary: The weights inside the blocks of a residual network start independent, centred and sub-Gaussian with variance of order one, and the embeddings start at any values of bounded norm.
axis: initialization
source: "[[chaintron2026infinite]]"
locator: "Section 3.2; Section 3.3.1, Proposition 2"
review: draft
---

The input weights and the output weights of every neuron in every block of a [[Two-layer residual blocks divided by the depth times the block width|residual network with two-layer blocks]] start as $\sigma_u$ and $\sigma_v$ times vectors with independent coordinates of mean zero, variance one and bounded sub-Gaussian norm. They are independent across neurons and blocks and independent of the embeddings. The embeddings may start at any values for which the embedded inputs and the operator norm of the output embedding are bounded.

```quote
Assume Assumption 1 and independent centered sub-Gaussian internal initial weights as above. Let the finite ResNet and the Mean ODE in $\mathcal{H}_{D}$ have the same initial embeddings and same internal initialization law
```

## Remarks

- [[Random Gaussian embeddings and independent sub-Gaussian block weights]] is stronger: it also fixes how the embeddings are drawn.

---
type: assumption
summary: The matrix norms of the layers of the network are sub-multiplicative, so the norm of a product of the layers' Jacobians is at most the product of their norms.
axis: architecture
source: "[[barbero2025why]]"
locator: "Appendix D, before the restatement of Theorem 3.2"
review: draft
---

A matrix norm is sub-multiplicative when the norm of a product of two matrices is at most the product of their norms. The over-squashing bound of the attention-sink analysis applies for matrix norms that are sub-multiplicative, which lets the norm of the product of the layer Jacobians along a causal path be bounded by the product of the norms of the layers, which is what the bound is built from.

```quote
Our result applies for matrix norms that are sub-multiplicative. This is true for induced operator norms, which include most common norms used traditionally in machine learning such as $\ell^{1}$ or $\ell^{2}$ vector norms and their corresponding matrix norms.
```

## Remarks

- The condition holds for the operator norm of any matrix and is the standard choice; the source states it as a condition on the norms it uses, not on the network, and the proof uses it to turn a chain rule into a product of layer bounds.
- A bound that used a norm that is not sub-multiplicative on the products of the layers' Jacobians would not decompose over the layers this way.
- The condition is on the norms, not on the values of the Jacobians: the layers can still be expanding, the bound just multiplies their expansion.

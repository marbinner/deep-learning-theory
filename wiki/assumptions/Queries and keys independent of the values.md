---
type: assumption
summary: In every layer the queries and keys that produce the attention weights are independent of the value vectors they multiply, so the attention does not depend on the values.
axis: architecture
source: "[[barbero2025why]]"
locator: "Section 3.1, Theorem 3.2, and Appendix D"
review: draft
---

In every layer of the transformer, the queries and keys from which the attention weights are computed are independent of the value vectors that the weights multiply, so the attention of a layer does not depend on the values it reweights. This is what lets the derivative of the value representation be taken with the attention weights held fixed, which is how the over-squashing bound for multi-head attention is derived; the source also does not push the derivatives through the softmax, as the earlier over-squashing bound of [[barbero2024glasses]] does not.

```quote
Like Barbero et al. (2024), we assume for simplicity that the queries and keys are independent of the values. This is to not distract from the main point of the result as it would otherwise make the result very messy due to the need to push the partial derivatives through the softmax function.
```

## Remarks

- The condition is an idealisation: in a trained transformer the queries and keys and the values all come from the same residual stream, so the attention does depend on the values. The source uses it to obtain a closed bound rather than a derivative through the softmax.
- It is the condition the over-squashing bound of [[barbero2025why]] inherits from the single-head bound of [[barbero2024glasses]], extended here to multi-head attention.
- Without it the chain rule picks up the dependence of the attention on the values, and the sensitivity bound gains terms that the source does not compute.

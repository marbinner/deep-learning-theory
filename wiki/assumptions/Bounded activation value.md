---
type: assumption
summary: The activation values of the transformer layers are bounded, a condition that Theorem 5.2 of the source names in its hypothesis.
axis: architecture
source: "[[saunshi2025]]"
locator: "Theorem 5.2"
architectures: ["[[Transformers]]"]
review: draft
---

The activation values of the transformer layers are bounded by a constant. The source states this condition in the hypothesis of Theorem 5.2 as "bounded activation value" and gives no numerical bound.

```quote
For any transformer $p_{\theta}$ with $L$ layers, $d$ embedding size, $d_{\mathsf{FF}}$ hidden dimension for MLP, $H$ attention heads with $d_{\mathsf{ATTN}}$ hidden dimension, at most $R$ distinct transformer layers and bounded activation value
```

## Remarks

- This is a condition on the values a layer computes, not the condition [[Bounded activation]] that the activation function of a multilayer perceptron is bounded: the source of this note states it for a transformer with layers of its own, and its proof of Theorem 5.2 uses constants larger than the largest pre-activation and attention inner product to deactivate unused MLP neurons and heads (Appendix B.2.1).
- The source states the condition once, in the hypothesis of Theorem 5.2, and does not repeat it in the statement of its proof (Appendix B.2.1).

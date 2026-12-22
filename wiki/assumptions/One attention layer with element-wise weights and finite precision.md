---
type: assumption
axis: architecture
summary: The transformer has a single attention layer. Its attention weights are one fixed function of each score, with or without normalization over the positions, and all numbers have finitely many bits.
source: "[[ma2026transformers]]"
locator: "Section 2, Eqs. (1) to (5); Definition 3.1 and Theorem 3.3"
architectures: ["[[Transformers]]"]
review: draft
---

The model has one attention layer with any number of heads, followed by a ReLU, a residual connection and a linear readout. The weight with which one position attends to another is a function of the score of the two, the same function for all pairs. The weights may be normalized to sum to one, as in a softmax, or not. All numbers in the layer are rounded to a finite number of bits.

```quote
Any one-layer transformer with the architecture of Section 2, with element-wise attention activation $\phi$, either normalized or unnormalized, with $H$ heads, embedding dimension $d$, and $p$-bit precision
```

## Remarks

- Softmax attention and linear attention are both covered.
- The number of bits is at least the base-two logarithm of the length of the input. Every attention weight and every term of the weighted sum is rounded before the sum is taken. The vectors that a head adds up have at most the embedding dimension (Definition 3.1). The count of bits in the lower bound uses all three.

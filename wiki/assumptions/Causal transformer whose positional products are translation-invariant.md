---
type: assumption
summary: The model is a causal transformer with learned absolute positional encodings, parameters at finite precision and any width, whose every product of parameters through the positional encodings is the same at every offset.
axis: architecture
source: "[[huang2025formal]]"
locator: "Section 2 and Definition 4"
review: draft
---

The model is a causal transformer with learned absolute positional encodings, or none, of context length $n$, and of any width. Its attention logits are scaled by the logarithm of the input length and rounded, like the exponentials of the softmax, to a fixed number of bits. Its feed-forward blocks have one hidden layer with ReLU or Heaviside units, and it has no layer normalization. Its parameters are written at a finite precision. Each product of parameters that involves the positional encodings, such as a positional encoding multiplied through the key and query matrices with another, is translation-invariant. It does not change when both positions are shifted by the same amount, and it is constant across positions when only one positional encoding enters. So the computation the transformer performs, and not only its output, is the same at every offset of the input in the context.

```quote
each parameter vector and matrix of $T$ is represented at $p$ bits of precision, for some $p\in\mathbb{N}$, (3) each product function involving positional encodings is translation-invariant. That is, every product function involving exactly one positional encoding is constant across positions, and for every
```

## Remarks

- The source writes the context length as `N(T)` and the hypothesis class at context length `n` as `Θ_n`. It calls translation invariance "a substantive condition" that it believes natural for length generalization (its Appendix G.6).
- An input of length $k$ is placed at any offset in the context, and the transformer must perform the task at every offset, following [[zhou2023what]].

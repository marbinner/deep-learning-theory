---
type: assumption
summary: The width (model dimension or padding tokens) grows at most polynomially in the input length, and the weights for each input length are computable in logarithmic space.
axis: architecture
source: "[[merrill2025little]]"
locator: "Theorem 3"
architectures: ["[[Transformers]]"]
review: draft
---

The width of a fixed-depth transformer — either its model dimension or its number of padding tokens — is at most polynomial in the input length $N$. To allow the width to grow with $N$, the weights of the transformer may depend on $N$, but the weights for input length $N$ must be computable in $\mathsf{L}$, logarithmic space in $N$. The source writes the input length as `n`; this note writes it $N$.

```quote
By assumption, we can construct an $\mathsf{L}$-uniform $\mathsf{TC}^{0}$ circuit family in which the transformer weights for sequence length $n$ are hardcoded as constants.
[...]
Thus, any function computable by a constant-depth, polynomial-width transformer is in $\mathsf{L}$-uniform $\mathsf{TC}^{0}$.
```

> [!notation]
> - $N$ — the input sequence length; the source writes it `n`.
> - $\mathsf{L}$ — the class of functions computable by a Turing machine using logarithmic space.

## Remarks

- The condition is needed for the width-only upper bound of Theorem 3: without a computability condition on the weights as the width grows, non-uniform circuits could be encoded directly into them.
- The source notes that width here includes both the model dimension and padding tokens (Theorem 3, citing Pfau et al., 2024).
- In the source's Theorem 3 the depth is fixed ([[Constant depth as the input length grows]]); this assumption restricts how the width and weights may vary with $N$.

---
type: result
summary: A fixed-depth transformer whose width is at most polynomial in the input length and whose weights for each length are computable in logarithmic space is simulated by log-space-uniform TC0 circuits.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2025little]]"
locator: "Theorem 3 and Appendix E"
assumes: ["[[Constant depth as the input length grows]]", "[[Polynomial width with log-space computable weights]]", "[[Formal-language recognition task]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Depth-to-width tradeoff in transformers]]"]
review: draft
---

Let $T$ be a fixed-depth transformer whose width — its model dimension or its number of [[Padding-token adjacency-matrix encoding|padding tokens]] — grows at most polynomially in the input length $N$, and whose weights for input length $N$ are computable in logarithmic space $\mathsf{L}$. Then $T$ can be simulated by a log-space-uniform family of constant-depth polynomial-size threshold circuits, so $T$ lies in $\mathsf{L}$-uniform [[TC0]]. The condition is a restriction on the architecture and on the regime, since depth is fixed while width may grow with $N$ (Theorem 3).

```quote
By assumption, we can construct an $\mathsf{L}$-uniform $\mathsf{TC}^{0}$ circuit family in which the transformer weights for sequence length $n$ are hardcoded as constants.
[...]
Thus, any function computable by a constant-depth, polynomial-width transformer is in $\mathsf{L}$-uniform $\mathsf{TC}^{0}$.
```

> [!notation]
> - $N$ — the input sequence length; the source writes it `n`.
> - $\mathsf{L}$ — the class of functions computable by a Turing machine using logarithmic space.
> - $T$ — the fixed-depth transformer that is simulated.

## Proof

The source proves Theorem 3 in Appendix E, extending Merrill and Sabharwal (2023b): by assumption the $\mathsf{L}$-uniform threshold circuit family hardcodes the transformer weights for length $N$ as constants, and standard simulation arguments replace each self-attention and feedforward sublayer by a constant-depth threshold circuit of polynomial size (Appendix E).

## Remarks

- The width includes both the model dimension and padding tokens (Theorem 3, citing Pfau et al., 2024).
- The source concludes that to solve a problem outside $\mathsf{TC}^0$ by width alone, width must grow superpolynomially with the input length, whereas logarithmic depth suffices for regular language recognition and connectivity (Section 6 and Figure 1).
- The condition that the weights be computable in logarithmic space is essential to the uniformity of the simulating circuit family; a non-uniform family of weights could encode arbitrary computations.

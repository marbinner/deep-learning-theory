---
type: assumption
summary: The residual block is three times continuously differentiable with all its third derivatives in the state and the parameters uniformly bounded.
axis: architecture
source: "[[feng2026law]]"
locator: "Assumption 4.2"
review: draft
---

The residual block $F$ of an [[Inverse-depth scaling of residual blocks|inverse-depth residual network]] belongs to $C^3$, and all third derivatives of $F$ in $(z, \theta)$ are uniformly bounded. The source states this condition on top of its Assumption 2.2, so a block that meets it also meets [[Smooth residual block with bounded derivatives]].

```quote
Assumption 2.2 holds, $\phi\in C^{3}$, and all third derivatives of $\phi$ in $(z,\theta)$ are uniformly bounded. Constants in this subsection may depend on $T$, $C_{0}$, $V$, and the regularity and data bounds; under Assumption 4.2, these include the third-derivative bounds.
```

> [!notation]
> - $T$ — the length of the training-time interval $[0, T]$ on which the source's results hold.
> - $U, W$ — trainable weight matrices, in the source's examples of admissible blocks.

## Remarks

- Only the central limit theorem of the source needs this condition: the law of large numbers (Theorem 3.4) and the well-posedness (Proposition 2.5) hold under the second-order bounds of [[Smooth residual block with bounded derivatives]] alone (Sections 3 and 4 of the source).
- The source's admissible examples — fixed nonlinear features with trainable coefficients, nonlinear features with trainable biases, and blocks with bounded weight parameterizations such as $\tanh(U)\tanh(\tanh(W)\tanh(z))$ — all meet it, with the $C_b^3$ bounds following from the product and chain rules (Section 2.3).
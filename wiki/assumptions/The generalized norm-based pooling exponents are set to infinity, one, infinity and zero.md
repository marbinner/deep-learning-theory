---
type: assumption
summary: The split generalized norm-based pooling exponents are set to infinity, one, infinity and zero in the proof of Theorem 1.
axis: architecture
source: "[[ko2021learning]]"
locator: "Appendix A.2, proof of Theorem 1"
review: draft
---

In the proof of Theorem 1 the four exponents of the split [[Generalized norm-based pooling|generalized norm-based pooling]] are fixed at the source's setting: the positive part uses exponent `infinity` and normalizing exponent `infinity`, and the negative part uses exponent `one` and normalizing exponent `zero`. The source writes the setting as `(p^{+},p^{-},q^{+},q^{-})=(\infty,1,\infty,0)`. At this setting the positive part vanishes and the negative part aligns with the [[Harmonic task|harmonic target]].

```quote
Assume $(p^{+},p^{-},q^{+},q^{-})=(\infty,1,\infty,0)$. Then every output of $\textsc{GNP}^{+}$ goes to zero regardless of inputs and $\textsc{GNP}^{-}$ aligns with the target function equation 7.
```

## Remarks

- This condition is part of the proof of Theorem 1 rather than its formal statement; the theorem statement leaves the exponents unstated, while the proof sets them to this value.
- The theorem does not show that gradient-based training of the GNP parameters reaches this setting ([[A one-layer GNN with generalized norm-based pooling learns the harmonic task in the NTK regime]]).

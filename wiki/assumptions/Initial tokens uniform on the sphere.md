---
type: assumption
summary: "The initial tokens are drawn independently from the uniform distribution on the unit sphere."
axis: data
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 6.9"
review: draft
---

The initial tokens of the [[self-attention flow of tokens on the sphere]], $x_1(0), \dots, x_N(0)$, are independent draws from the uniform distribution on the unit sphere $\mathbb{S}^{d-1}$. A statement under this condition holds with probability one over the initial configuration, or with an explicit probability, and says nothing about a particular configuration.

```quote
Consider a sequence $(x_{i}(0))_{i\in[n]}$ of $n$ i.i.d. uniformly distributed points on $\mathbb{S}^{d-1}$, and let $(x_{i}(\cdot))_{i\in[n]}\in C^{0}(\mathbb{R}_{\geq 0};(\mathbb{S}^{d-1})^{n})$ denote the unique solution to the corresponding Cauchy problem for (SA).
```

## Remarks

- The condition is on the data, the input sequence of the flow. It is the random version of [[Almost every initial token configuration]]: the uniform distribution gives measure zero to the null sets that the deterministic theorems exclude.
- The source motivates it from positional encoding: when the positional encoding is random, the initial tokens are random vectors, and normalizing them puts them on the sphere.

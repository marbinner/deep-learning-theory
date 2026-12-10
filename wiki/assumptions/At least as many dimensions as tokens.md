---
type: assumption
summary: "The dimension of the space the tokens live in is at least the number of tokens."
axis: regime
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 6.3"
review: draft
---

The dimension $d$ of the ambient space is at least the number $N$ of tokens of the [[self-attention flow of tokens on the sphere]], $d \ge N$. Then $N$ points on the sphere of dimension $d-1$ lie in an open hemisphere with probability one when they are drawn uniformly at random, which is what the exponential clustering result needs.

```quote
Let $n\geq 1$ and $\beta>0$. Suppose $d\geqslant n$. Consider the unique solution $(x_{i}(\cdot))_{i\in[n]}\in C^{0}(\mathbb{R}_{\geq 0};(\mathbb{S}^{d-1})^{n})$ to the Cauchy problem
for (SA) or (USA), corresponding to an initial sequence of points $(x_{i}(0))_{i\in[n]}\in(\mathbb{S}^{d-1})^{n}$ distributed uniformly at random.
```

## Remarks

- The condition is on the regime, the relation between the two sizes $d$ and $N$, and not on the data: the theorem is stated for uniform initial tokens, and this condition says that there are at least as many directions as tokens.
- The source uses Wendel's theorem to relate the two: when $d \ge N$, uniform points lie in an open hemisphere almost surely, and the cone-collapse lemma then gives the exponential rate.

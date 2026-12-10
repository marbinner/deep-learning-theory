---
type: assumption
summary: The support of the training distribution contains a connected set that every ray from the origin meets.
axis: data
source: "[[xu2021how]]"
locator: "Theorem 2"
review: draft
---

The support of the training distribution contains a connected set such that every ray from the origin meets it: for every non-zero vector, some positive multiple of it lies in the set. The set may be a hypercube that contains the origin, or any other connected set that surrounds the origin in every direction.

```quote
Suppose $\{\bm{x}_{i}\}_{i=1}^{n}$ is sampled from a distribution whose support $\mathcal{D}$ contains a connected subset $\mathcal{S}$, where for any non-zero $\bm{w}\in\mathbb{R}^{d}$, there exists $k>0$ so that $k\bm{w}\in\mathcal{S}$.
```

## Remarks

- The source writes the support as `\mathcal{D}` and the connected subset as `\mathcal{S}`. This note states the condition without symbols, because $\mathcal{D}$ is the distribution of the data in this wiki.
- The condition rules out training distributions confined to a half-space or to a lower-dimensional subspace through the origin. In the source's Figure 3 and Figure 4(b), fixing one coordinate to a positive value or to a constant violates it, and the network then extrapolates a linear target badly.
- The condition is about the support and not about the number of examples; the source proves the finite version separately, with $2d$ examples that contain an orthogonal basis and its negative (Lemma 1).

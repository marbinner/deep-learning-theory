---
type: result
summary: A design matrix with independent standard Gaussian entries satisfies the restricted isometry condition for stable recovery with overwhelming probability once the sparsity is at most a constant multiple of n / log(d/n).
rigor: proved
kind: proposition
provenance: published
source: "[[candes2006stable]]"
locator: "Section 1.3"
about: ["[[Compressed sensing]]"]
assumes: ["[[Gaussian measurement matrix]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
review: draft
---

Let the design matrix $X \in \mathbb{R}^{n \times d}$ with $d>n$ (more columns than rows) satisfy the [[Gaussian measurement matrix|Gaussian measurement condition]], and let $r$ be a sparsity. Then, with overwhelming probability, the restricted isometry constants of $X$ satisfy

$$\delta_{3r} + 3 \delta_{4r} < 2,$$

the condition used by [[Basis pursuit with a noise bound recovers a sparse signal to within the noise level|the stable recovery theorem]], whenever the sparsity $r$ is at most a constant multiple of $n / \log(d/n)$.

```quote
Random matrices with i.i.d. entries. Suppose the entries
of $A$ are i.i.d. Gaussian with mean zero and variance $1/n$,
then [17, 5, 10] show that the condition
for Theorem 1 holds with overwhelming probability when

$$S\leq C\cdot n/\log(m/n).$$
```

> [!notation]
> - $r$ — the number of nonzero coordinates of the target.
> - $\delta$ — the restricted isometry constant of the design matrix, at the order written in its subscript.

## Proof

The source states this in Section 1.3 as an example of matrices satisfying the condition of Theorem 1, citing [17, 5, 10], and does not reproduce the proof. It also states the same conclusion for binary matrices with independent entries $\pm 1/\sqrt{n}$ with equal probability and gives a weaker logarithmic threshold for random Fourier rows and other orthogonal measurement ensembles.

## Remarks

- The source writes `A` for the measurement matrix, with entries Gaussian of mean zero and variance $1/n$, and `m` for the signal dimension; this note writes $X$, the source's matrix scaled by $\sqrt{n}$, whose entries are standard normal, and $d$ for the signal dimension.
- "With overwhelming probability" is the source's term; it means a probability tending to one as the number of measurements grows in the regime stated by the source.
- The source writes the threshold as `S <= C n / log(m/n)` for a constant `C`; this note states the same threshold in words, with `S` equal to $r$ and `m` equal to $d$.

---
type: assumption
summary: Each entry of the design matrix is an independent standard normal random variable.
axis: data
source: "[[candes2006stable]]"
locator: "Section 1.3"
review: draft
---

Each entry of the design matrix $X \in \mathbb{R}^{n \times d}$ is an independent standard normal random variable: the entries are independent draws from $\mathcal{N}(0, 1)$.

```quote
Random matrices with i.i.d. entries. Suppose the entries
of $A$ are i.i.d. Gaussian with mean zero and variance $1/n$,
then [17, 5, 10] show that the condition
for Theorem 1 holds with overwhelming probability when

$$S\leq C\cdot n/\log(m/n).$$
```

## Remarks

- The source writes `A` for the measurement matrix, with `n` rows and `m` columns, whose entries are Gaussian with mean zero and variance $1/n$. This note writes the wiki's design matrix $X \in \mathbb{R}^{n \times d}$, which is the source's matrix scaled by $\sqrt{n}$ and so has entries of mean zero and variance $1$, and writes $d$ for the source's number of columns.
- The source states the same conclusion for binary matrices with independent entries $\pm 1/\sqrt{n}$ with equal probability; this note states the Gaussian case only.

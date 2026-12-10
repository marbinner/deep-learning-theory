---
type: assumption
summary: The sample size and the number of nonzero modes of the kernel grow together with their ratio held fixed, the proportional limit of a white band-limited spectrum.
axis: regime
source: "[[canatar2021spectral]]"
locator: "Results, band-limited RKHS section"
review: draft
---

The sample size $n$ and the number $N$ of nonzero eigenvalues of the kernel grow together with their ratio held fixed,

$$\frac{n}{N} \to \alpha \in (0, \infty),$$

in the limit $n, N \to \infty$.

```quote
We study this model in the thermodynamic limit. We find that the natural scaling is to take $P\to\infty$ and $N\to\infty$ with $\alpha=P/N\sim\mathcal{O}(1)$, and $D\sim O(1)$ (or $D=N\sim\mathcal{O}(P)$ in the linear regression case), leading to the generalization error:
```

> [!notation]
> - $N$ — the number of nonzero eigenvalues of the kernel, the dimension of the feature space the kernel spans.
> - $\alpha$ — the ratio of the sample size to the number of nonzero modes, held fixed in the limit.

## Remarks

- The source writes the sample size with a capital letter, the number of modes with $N$, the ratio with $\alpha$ and the input dimension with a capital letter; the input dimension is $d$ in this wiki. This note keeps $\alpha$ and $N$, because no note on this page uses them for anything else.
- This is the proportional limit of [[Proportional asymptotics]] for a kernel with a white band-limited spectrum: every nonzero eigenvalue equals $1/N$, and the ratio that governs the error is the sample size over the number of modes, not over the input dimension. For linear regression with isotropic inputs the two coincide, the source notes, since then $N = d$.
- The limit is taken with the input dimension of order one, except in the linear-regression case $N = d$, where the dimension grows with the sample size.
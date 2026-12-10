---
type: assumption
summary: The sample size is a fixed power of the input dimension, with the power held fixed as the dimension grows; the limit in which the learning stages of a rotationally invariant kernel appear.
axis: regime
source: "[[bordelon2020spectrum]]"
locator: "Section 3.1"
review: draft
---

The input dimension $d$ grows to infinity and the sample size is a fixed power of it,

$$n = c\, d^{s},$$

with $c > 0$ fixed and $s$ a non-negative integer held fixed as $d \to \infty$.

```quote
To make this intuition more precise, we now discuss an informative limit $d\to\infty$ where the degeneracy factor approaches to $N(d,k)\sim{d^{k}}/{k!}$. In the following, we replace eigenfunction index $\rho$ with index pair $(k,m)$. Eigenvalues of the kernel scales with $d$ as $\lambda_{k}\sim N(d,k)^{-1}$ (Smola et al., 2001) in the $d\to\infty$ limit, as we verify numerically in Figure 1 for NTK. If we take $p=\alpha d^{\ell}$ for some integer degree $\ell$, then $E_{km}$ exhibits three distinct learning stages.
```

> [!notation]
> - $c$ — the constant that scales the sample size against the power of the input dimension.
> - $s$ — the integer power of the input dimension that sets the sample size.

## Remarks

- The source writes the sample size with a lowercase letter, the exponent with a Greek letter and the degree with a Greek letter subscripted on the eigenvalue; this note writes $n$, $c$ and $s$, because the Greek letter names the sample-over-mode ratio on this page and the degree keeps its name `k`. The power of the dimension is written `\ell` by the source, which is the loss in this wiki's notation ([[Notation for losses and risks]]), so this note writes it $s$.
- The limit is informative at every degree: at $n = c\, d^{s}$ the modes of degree below $s$ are learned, the modes of degree $s$ are being learned, and the modes above $s$ are not yet learned, so the curve shows one stage per power of $d$ ([[bordelon2020spectrum]], Section 3.1).
- The source states the limit for dot-product kernels on the unit sphere with monotonically decaying spectra, where the degeneracy of degree `k` grows as $d^k / k!$ and the eigenvalues scale as its reciprocal; the condition here names only the scaling of the sample size, and the results that cite it state the rest.
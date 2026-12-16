---
type: assumption
summary: "In the Sobolev regime the target has smoothness above half the dimension and the feature space is truncated to order square root of n eigenfunctions."
axis: regime
source: "[[soleymani2026efficient]]"
locator: "Section 4.1"
review: draft
---

In the Sobolev regime, the target lies in $\mathcal{H}^s(\mathcal{M})$ for some $s>d/2$, with $\alpha:=2s/d$. The infinite-dimensional Sobolev problem is truncated to the subspace $\mathcal{H}$ spanned by the first
$$r:=n^{1/(1+\alpha)}=O(\sqrt n)$$
eigenfunctions of the Laplace–Beltrami operator, with vanishing polynomial approximation error. In the finite-dimensional regime, $\mathcal{H}$ is an arbitrary finite-dimensional Hilbert feature space and $r:=\dim(\mathcal{H})$.

```quote
To state our theoretical guarantees, we take a closer look at the spectral averaging framework of Soleymani et al. (2025b). Throughout, we consider hypothesis classes $\mathcal{H}$ that are either finite-dimensional, or Sobolev spaces of order $s>\tfrac{d}{2}$.

The spectral-averaging algorithm of Soleymani et al. (2025b) shows that, for Sobolev spaces, the problem of learning with exact invariances can be reduced to solving an infinite collection of finite-dimensional convex quadratic programs with linear constraints. Each program corresponds to an eigenspace of the Laplace–Beltrami operator associated with the data manifold $\mathcal{M}$, and the reduction relies on tools from differential geometry and spectral theory.

To obtain a computationally efficient procedure, Soleymani et al. (2025b) truncate this infinite collection and solve only finitely many quadratic programs. This yields an approximation to the original optimization problem while incurring a negligible approximation error. Concretely, with a slight abuse of notation, let $\mathcal{H}$ denote the subspace of the Sobolev space $\mathcal{H}^{s}(\mathcal{M})$ spanned by the first
$r\coloneqq n^{1/(1+\alpha)}=\mathcal{O}(\sqrt{n})$ eigenfunctions, $\alpha\coloneqq\tfrac{2s}{d}$.
This truncation is canonical and reduces learning in $\mathcal{H}^{s}(\mathcal{M})$ to a finite-dimensional problem in $\mathcal{H}\subseteq L^{2}(\mathcal{M})$, with approximation error that vanishes at a polynomial rate in $n$. Consequently, we can focus on finite-dimensional hypothesis spaces with
$r\coloneqq\dim(\mathcal{H})$.
```

> [!notation]
> - $s$ — the Sobolev smoothness order of the target; $s>d/2$.
> - $\alpha$ — the ratio $2s/d$.
> - $r$ — the truncation dimension; $r=O(\sqrt n)$ in the Sobolev regime.
> - $\mathcal{M}$ — the input manifold.

## Remarks

- The source says the truncation is canonical and incurs vanishing polynomial approximation error; it states the truncation dimension in Eq. (9) of Section 4.1.
- In the finite-dimensional regime the sample complexity is $O(\dim(\mathcal{H})/n)$; in the Sobolev regime it is $O(n^{-s/(s+d/2)})$.

---
type: result
summary: For a two-layer ReLU network on the unit sphere, the neural tangent kernel eigenvalues decrease with the degree of the spherical harmonic, so lower degrees are the easier directions.
rigor: proved
kind: theorem
provenance: published
source: "[[cao2021understanding]]"
locator: "Theorem 4.3 and Corollaries 4.6 and 4.7"
assumes: ["[[Inputs uniform on the unit sphere]]"]
uses: ["[[Spherical harmonics]]"]
review: draft
---

For a two-layer ReLU network with [[inputs uniform on the unit sphere]], the [[neural tangent kernel]] is a Mercer kernel whose eigenfunctions are [[spherical harmonics]]. Let $\nu_k$ be the eigenvalue of a spherical harmonic of degree $k$. The source gives $\nu_0=\nu_1=\Omega(1)$, $\nu_k=0$ for odd $k\ge3$, and for even $k$

$$\nu_k=\Omega\!\left(\max\{d^{-k+1},k^{-d-1}\}\right).$$

Thus for $k\gg d$ the source's bound is $\Omega(k^{-d-1})$, and for $d\gg k$ it is $\Omega(d^{-k+1})$. Along the even degrees the bound decreases as the degree grows, and the source concludes that the lower-degree harmonics are the easier directions to learn.

```quote
In particular, we show that when the input data follow uniform distribution over the unit sphere, the eigenvalues of neural tangent kernel are $\mu_{k}=\Omega(\max\{k^{-d-1},d^{-k+1}\})$, $k\geq 0$, with corresponding eigenfunctions being the $k$-th order spherical harmonics. [...] Specifically, we have $\mu_{k}=\Omega\left(k^{-d-1}\right)$ when $k\gg d$ and $\mu_{k}=\Omega\left(d^{-k+1}\right)$ when $d\gg k$, $k=2,4,6,\ldots$.
```

> [!notation]
> - $\nu_k$ — the neural tangent kernel eigenvalue of a spherical harmonic of degree $k$. The source writes it `\mu_{k}`, the eigenvalue of the integral operator of the kernel with respect to the uniform distribution on the unit sphere.

## Proof

In the source, Theorem 4.3 gives the Mercer decomposition and the order of the eigenvalues, using the addition formula for spherical harmonics and the eigenvalues of the arc-cosine kernel. Corollaries 4.6 and 4.7 combine this with [[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]] for the cases $k\gg d$ and $d\gg k$.

## Remarks

The vanishing of the odd degrees above one is a property of the two-layer ReLU kernel without a bias term, the source's network: the source proves it from the orthogonality of the Legendre polynomial of degree $k$ to polynomials of lower degree, because the Legendre polynomial shares the parity of $k$ (the proof of Theorem 4.3, Appendix B.3). See also [[A bias-free two-layer ReLU network cannot represent odd frequencies above one]], where the same vanishing is proved for the bias-free architecture, and adding a bias removes it. The paper notes that the conditions on the sample size and width depend exponentially on the degree or the dimension, which it argues is unavoidable because there are many independent low-degree polynomials.
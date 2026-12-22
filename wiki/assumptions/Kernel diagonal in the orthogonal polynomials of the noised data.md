---
type: assumption
axis: [data, architecture]
summary: The kernel has the orthogonal polynomials of the noised data as eigenfunctions, and its coefficient for a polynomial depends on the polynomial only through the degree.
source: "[[urfin2026first]]"
locator: "Appendix D.1, Eq. (49)"
review: draft
---

Orthogonalize the monomials in the coordinates of the input with respect to the distribution of the noised data. The kernel is a sum over these polynomials: a polynomial of degree $k$ enters as its product at the two inputs, with a coefficient of order $d^{-k}$ that is the same for all polynomials of that degree up to a combinatorial factor. The orthogonal polynomials are then the eigenfunctions of the kernel.

```quote
This assumption implies that these polynomials are the eigenfunctions of the kernel. For the uniform distribution on the sphere $\mathbb{S}^{d-1}(\sqrt{d})$, every dot-product kernel is diagonal in the spherical harmonics, with eigenvalues depending only on the degree [12, 31]; for the isotropic Gaussian $\mathcal{N}(0,\sigma^{2}\bm{\mathrm{I}}_{d})$ the degree-only form holds asymptotically in $d$
```

## Remarks

- The condition joins the kernel and the data. By the source, a kernel that is a function of the inner product meets it for inputs uniform on the sphere, and for isotropic Gaussian inputs in the limit of large $d$.
- For data with a general covariance it is an extra assumption, which the source needs for its results at sample sizes of a higher power of the dimension.

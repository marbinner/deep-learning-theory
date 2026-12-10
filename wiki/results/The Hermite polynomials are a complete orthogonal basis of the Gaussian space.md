---
type: result
summary: For a standard Gaussian input, the Hermite polynomials normalized by the square root of the factorial form a complete orthonormal basis of the square-integrable functions.
rigor: proved
kind: theorem
provenance: published
source: "[[odonnell2014analysis]]"
locator: "Proposition 11.30 and Proposition 11.33"
assumes: ["[[Isotropic Gaussian covariates]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Probabilists' Hermite polynomials]]"]
review: draft
---

Let the inputs be [[isotropic Gaussian covariates]], $Z \sim \mathcal{N}(0, I_d)$. Then the multivariate Hermite polynomials normalized as $\mathrm{He}_\alpha/\sqrt{\alpha!}$, over all multi-indices $\alpha$, are orthonormal under the standard Gaussian measure and their finite linear combinations are dense in the space of functions $f$ with $\mathbb{E}[f(Z)^2] < \infty$: they form a complete orthonormal basis of that space. In one dimension, the polynomials $\mathrm{He}_k/\sqrt{k!}$ are a complete orthonormal basis of the square-integrable functions of a standard normal variable.

```quote
Proposition 11.30. The Hermite polynomials $(h_j)_{j\in\mathbb{N}}$ form a complete orthonormal basis for $L^2(\mathbb{R},\gamma)$. They are also a "Fourier basis", since $h_0=1$. [...] Proposition 11.33. The Hermite polynomials $(h_\alpha)_{\alpha\in\mathbb{N}^n}$ form a complete orthonormal (Fourier) basis for $L^2(\mathbb{R}^n,\gamma)$.
```

> [!notation]
> - $\alpha$ — a multi-index, a vector of non-negative integers.

## Proof

In the source, the univariate case is Proposition 11.30 and the multivariate case Proposition 11.33. Section 11.2 obtains the polynomials by Gram--Schmidt orthogonalization of the monomials $1, z, z^2, \dots$, which are complete in the square-integrable functions of a standard normal variable by Theorem 11.22; orthonormalizing a complete set leaves a complete orthonormal set, which is the content of Proposition 11.30. Proposition 11.33 takes products of the one-dimensional basis over the coordinates, as Proposition 8.13 does for the Boolean cube, and the product of complete orthonormal bases is complete and orthonormal under the product measure.

## Remarks

- Complete means that the finite linear combinations are dense: every square-integrable function is a limit in mean square of its partial expansions, and the representation is unique. A general function is not a finite combination of the polynomials; a polynomial is.
- The basis is the Gaussian analogue of the Fourier basis, and the polynomials of total degree $k$ span the part of a function at degree $k$: the projection of $f$ on them is what the $k$-th Hermite coefficients measure.
- The theorem is about a function space and not about a model system: it fixes the distribution of the input and nothing else, which is why the result lists every other part of a learning setup under `independent-of`.
- Some notes of the wiki write the basis with the monic polynomials $\mathrm{He}_k$; orthonormality then carries the factor $k!$ in the inner products, as in [[Probabilists' Hermite polynomials]].
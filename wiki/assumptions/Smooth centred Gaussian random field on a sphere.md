---
type: assumption
summary: The objective is a centred Gaussian random field on a sphere whose sample paths are smooth and whose gradient and Hessian have a non-degenerate joint distribution with a modulus-of-continuity condition on the Hessian covariances.
axis: objective
source: "[[auffinger2013random]]"
locator: "Lemma 3.1"
review: draft
---

The objective is a centred Gaussian random field $\mathcal{L}$ on the sphere $\mathbb{S}^{p-1} \subset \mathbb{R}^p$. Under the finite-atlas hypotheses of [[auffinger2013random]], the joint distribution of the first and second derivatives in every chart is non-degenerate and the covariances of the second derivatives satisfy the logarithmic modulus-of-continuity condition (3.3); these hypotheses ensure that the field is almost surely a Morse function whose gradient and Hessian exist in the $L^2$ sense.

```quote
Let $f$ be a centered Gaussian field on $S^{N-1}$ and let $\mathcal{A}=(U_{\alpha},\Psi_{\alpha})_{\alpha\in I}$ be a finite atlas on $S^{N-1}$. Set $f^{\alpha}=f\circ\Psi_{\alpha}^{-1}:\Psi_{\alpha}(U_{\alpha})\subset\mathbb{R}^{N-1}\to\mathbb{R}$ and define $f^{\alpha}_{i}=\partial f^{\alpha}/\partial x_{i}$, $f^{\alpha}_{ij}=\partial^{2}f^{\alpha}/\partial x_{i}\partial x_{j}$. Assume that for all $\alpha\in I$ and all $x,y\in\Psi_{\alpha}(U_{\alpha})$ the joint distribution of $(f^{\alpha}_{i}(x),f^{\alpha}_{ij}(x))_{1\leq i\leq j<N}$ is non-degenerate, and (3.3) $$\max_{i,j}\big|\mathop{\rm Var}\nolimits(f^{\alpha}_{ij}(x))+\mathop{\rm Var}\nolimits(f^{\alpha}_{ij}(y))-2\mathop{\rm Cov}\nolimits(f^{\alpha}_{ij}(x),f^{\alpha}_{ij}(y))\big|\leq K_{\alpha}|\ln|x-y||^{-1-\beta}$$ for some $\beta>0$ and $K_{\alpha}>0$.
```

## Remarks

- The source writes the field `f` and the sphere dimension `N`; this wiki writes the objective $\mathcal{L}$ and the dimension $p$, the number of parameters.
- This is a condition on the objective alone. The [[Spherical spin-glass Hamiltonian]] is the special case in which the covariance is fixed to be $p$ times a power of the overlap; this assumption does not fix the covariance and so also covers other centred Gaussian fields on the sphere.
- The source takes the hypotheses from Corollaries 11.3.2 and 11.3.5 of Adler and Taylor's book, and they ensure that the field is almost surely a Morse function with gradient and Hessian existing in the $L^2$ sense (Lemma 3.1 and its proof).

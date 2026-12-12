---
type: definition
kind: object
summary: The S-transform of a random matrix ensemble, defined from the moment generating function of its spectral distribution, which turns the spectrum of a product of freely independent matrices into the product of the spectra of the factors.
source: "[[pennington2017resurrecting]]"
locator: "Equation (10) and the sentence after it"
review: draft
---

> [!notation]
> - $G$ — a random matrix whose S-transform is defined.
> - $N$ — the size of the matrix, sent to infinity.
> - $M_G$ — the moment generating function of the limiting spectral distribution of $G$: $M_G(z) = \sum_{k \ge 1} m_k z^{-k}$ with $m_k$ the limiting $k$-th moments.
> - $z$ — the argument of the transforms, a complex number off the real axis.
> - $\rho_G$ — the limiting spectral density of the random matrix $G$.
> - $A$ — a freely independent random matrix whose product with another free matrix has S-transform equal to the product of the S-transforms.
> - $T$ — the R-transform, the transform that is additive under free sums; the account of [[tarnowski2019dynamical]].
> - $J$ — the input-output Jacobian of a network, whose squared singular values are the eigenvalues of $J J^\top$.

Let $G$ be an $N \times N$ random matrix with limiting spectral density $\rho_G$, and let $M_G$ be its moment generating function. The **S-transform** of $G$ is

$$S_G(z) = \frac{1+z}{z\, M_G^{-1}(z)},$$

where $M_G^{-1}$ is the functional inverse of $M_G$. Its use is its behaviour under multiplication: if $A$ and $B$ are freely independent random matrices, then

$$S_{AB}(z) = S_A(z)\, S_B(z).$$

```quote
Finally, the S-transform [14, 15] is defined as,

$$S_{X}(z)=\frac{1+z}{zM_{X}^{-1}(z)}\,. $$

(10)

The utility of the S-transform arises from its behavior under multiplication. Specifically, if $\mathbf{A}$ and $\mathbf{B}$ are two freely-independent random matrices, then the S-transform of the product random matrix ensemble $\mathbf{A}\mathbf{B}$ is simply the product of their S-transforms,

$$S_{AB}(z)=S_{A}(z)S_{B}(z)\,. $$

(11)
```

## Remarks

- The S-transform is the multiplicative counterpart of the R-transform, which is additive under free sums: the R-transform of a sum of two mutually free ensembles is the sum of their R-transforms (the source's own notation, `R(X+Y)=R(X)+R(Y)`); when the ensemble has a finite mean the two are related by the mutually inverse maps $z = y S(y)$ and $y = z R(z)$, so either can be computed from the other. This is the account of [[tarnowski2019dynamical]] (its Section III.1), not of the source's paper, which defines only the S-transform.
- The source's own statement of the multiplicative property (its Eq. (11)) has no positivity clause; [[tarnowski2019dynamical]] states it with a positivity condition: "$S_{AB}(z)=S_{A}(z)S_{B}(z)$, provided $A$ and $B$ are mutually free and at least one is positive definite". For the input-output Jacobian $J$ of a network the relevant matrix is $J J^\top$, whose eigenvalues are the squared singular values of $J$.
- The definition above is the source's, with the source's own notation; the wiki writes the transpose $G^\top$ and the layer index in parentheses.
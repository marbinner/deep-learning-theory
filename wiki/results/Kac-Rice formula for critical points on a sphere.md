---
type: result
summary: For a smooth centred Gaussian field on a sphere, the mean number of critical points of a given index in a level set is an integral over the sphere of the density of the gradient at zero times a conditional Hessian determinant.
rigor: proved
kind: lemma
provenance: published
source: "[[auffinger2013random]]"
locator: "Lemma 3.1"
assumes: ["[[Smooth centred Gaussian random field on a sphere]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
about: ["[[Kac-Rice formula]]"]
review: draft
---

Let $\mathcal{L}$ be a [[Smooth centred Gaussian random field on a sphere|centred Gaussian field]] on the sphere $\mathbb{S}^{p-1}\subset\mathbb{R}^p$ satisfying the hypotheses of that condition, and for a Borel set $U\subset\mathbb{R}$ and an integer $k\ge 0$ let

$$\mathrm{Crit}_{p,k}(U) = \bigl\{\theta \in \mathbb{S}^{p-1} : \nabla_\theta \mathcal{L}(\theta) = 0,\ \mathcal{L}(\theta)\in U,\ \operatorname{index}\bigl(H(\theta)\bigr) = k\bigr\}$$

be the number of [[Critical point|critical points]] of $\mathcal{L}$ on the sphere whose value lies in $U$ and whose [[Index of a critical point|index]] is $k$, where $H(\theta)=\nabla_\theta^2\mathcal{L}(\theta)$ is the covariant Hessian restricted to the sphere. Then

$$\mathbb{E}\bigl[\mathrm{Crit}_{p,k}(U)\bigr] = \int_{\mathbb{S}^{p-1}} \mathbb{E}\Bigl[\lvert\det H(\theta)\rvert\,\mathbf{1}\bigl\{\mathcal{L}(\theta)\in U,\ \operatorname{index}\bigl(H(\theta)\bigr)=k\bigr\} \Bigm| \nabla_\theta \mathcal{L}(\theta)=0\Bigr]\,\rho_{\nabla\mathcal{L}(\theta)}(0)\,\mathrm{d}\theta,$$

where $\rho_{\nabla\mathcal{L}(\theta)}(0)$ is the probability density of the gradient of $\mathcal{L}$ at $\theta$ evaluated at zero and $\mathrm{d}\theta$ is the surface measure on the sphere.

```quote
Let $f$ be a centered Gaussian field on $S^{N-1}$ and let
$\mathcal{A}=(U_{\alpha},\Psi_{\alpha})_{\alpha\in I}$ be a finite atlas
on $S^{N-1}$. Set
$f^{\alpha}=f\circ\Psi_{\alpha}^{-1}:\Psi_{\alpha}(U_{\alpha})\subset\mathbb{R}^{N-1}\to\mathbb{R}$
and define $f^{\alpha}_{i}=\partial f^{\alpha}/\partial x_{i}$,
$f^{\alpha}_{ij}=\partial^{2}f^{\alpha}/\partial x_{i}\partial x_{j}$. Assume
that for all $\alpha\in I$ and all $x,y\in\Psi_{\alpha}(U_{\alpha})$ the joint distribution of
$(f^{\alpha}_{i}(x),f^{\alpha}_{ij}(x))_{1\leq i\leq j<N}$ is
non-degenerate, and

(3.3)

$$\max_{i,j}\big|\mathop{\rm Var}\nolimits(f^{\alpha}_{ij}(x))+\mathop{\rm Var}\nolimits(f^{\alpha}_{ij}(y))-2\mathop{\rm Cov}\nolimits(f^{\alpha}_{ij}(x),f^{\alpha}_{ij}(y))\big|\leq K_{\alpha}|\ln|x-y||^{-1-\beta}$$

for some $\beta>0$ and $K_{\alpha}>0$. For a Borel set
$B\subset\mathbb{R}$, let

(3.4)

$$\mathop{\mathrm{Crt}}\nolimits_{N,k}^{f}(B)=\sum_{\boldsymbol{\sigma}:\nabla f(\boldsymbol{\sigma})=0}\boldsymbol{1}\{i(\nabla^{2}f(\boldsymbol{\sigma}))=k,f(\boldsymbol{\sigma})\in B\}.$$

Then,
using $\mathrm{d}\boldsymbol{\sigma}$ to denote the usual surface measure on
$S^{N-1}$,

(3.5)

$\displaystyle\mathbb{E}\mathop{\mathrm{Crt}}\nolimits_{N,k}^{f}(B)$
$\displaystyle=\int_{S^{N-1}}\mathbb{E}\big[|\det\nabla^{2}f(\boldsymbol{\sigma})|\boldsymbol{1}\{f(\boldsymbol{\sigma})\in B,i(\nabla^{2}f(\boldsymbol{\sigma}))=k\}\,\big|\,\nabla f(\boldsymbol{\sigma})=0\big]\phi_{\boldsymbol{\sigma}}(0)\mathrm{d}\boldsymbol{\sigma}.$
```

> [!notation]
> - $U$ — the Borel set of real values in which the critical values of the field are counted.
> - $\mathrm{Crit}_{p,k}(U)$ — the number of critical points of $\mathcal{L}$ in $U$ whose index is $k$.
> - $\rho$ — a probability density of a random vector at a value: here the density of the gradient $\nabla\mathcal{L}(\theta)$ at zero.
> - $\operatorname{index}$ — the index of a symmetric matrix: the number of its negative eigenvalues.

## Proof

In [[auffinger2013random]], Lemma 3.1. The source obtains the identity from the Kac-Rice formula as it appears in Adler and Taylor's book ([AT07], Corollaries 11.3.2 and 11.3.5 and Theorem 12.4.1): the expected count is written as an integral over the sphere of the density of the gradient at zero times the conditional expectation of the absolute determinant of the covariant Hessian and the indicator of the level and index. The hypotheses of the lemma ensure that the field is almost surely a Morse function with square-integrable gradient and Hessian, and the paper verifies them for the spherical spin glass from the covariance identities of its Lemma 3.2.

## Remarks

- The source writes the field `f`, the sphere dimension `N`, the level set `B`, the count `\mathrm{Crt}^f_{N,k}`, the index map `i`, the density `\phi` and the covariant Hessian `\nabla^{2}f`. This wiki writes $\mathcal{L}$, $p$, $U$, $\mathrm{Crit}_{p,k}$, $\operatorname{index}$, $\rho$ and $H$, following [[Notation]], and links the index to [[Index of a critical point]].
- The source's formula counts critical points of $\mathcal{L}$ itself, not of its gradient as a map; for a real-valued function the two are the same set, and the determinant is that of the Hessian, which is the Jacobian of the gradient. On a manifold the Hessian is the covariant one and the sphere has no boundary.
- The source's display (3.5) is the formula following (12.4.4) of Adler and Taylor without the factor $(-1)^k$, because the count of critical points is not the Euler characteristic of an excursion set (the proof of Lemma 3.1).
- The result is an identity for the mean count, and the source uses it in that form to express the complexity of the spherical spin glass through the eigenvalues of a matrix of the Gaussian orthogonal ensemble (Theorem 2.1 of [[auffinger2013random]]).

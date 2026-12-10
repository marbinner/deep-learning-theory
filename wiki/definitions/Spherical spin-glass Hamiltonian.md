---
type: definition
kind: object
summary: A random homogeneous polynomial of a given degree on the sphere of radius the square root of the dimension, with independent Gaussian couplings; the model whose critical points are counted.
axis: objective
source: "[[auffinger2013random]]"
locator: "Eq. (2.1) and Eq. (2.2)"
review: draft
---

For an integer $D\ge 2$ and a dimension $\Lambda\ge D$, let $J_{i_1\cdots i_D}$, for $i_1,\dots,i_D\in[\Lambda]$, be independent standard normal variables. The **$D$-spin spherical spin-glass Hamiltonian** is the random function

$$\mathcal{L}_{\Lambda,D}(w)=\frac{1}{\Lambda^{(D-1)/2}}\sum_{i_1,\dots,i_D=1}^{\Lambda}J_{i_1\cdots i_D}\,w_{i_1}\cdots w_{i_D}$$

of the vector $w\in\mathbb{R}^{\Lambda}$ on the sphere $\frac{1}{\Lambda}\sum_{i=1}^{\Lambda}w_i^2=1$, the sphere of radius $\sqrt{\Lambda}$. It is a centred Gaussian process on that sphere whose variance at every point is $\Lambda$. A **critical point** of the Hamiltonian is a point of the sphere at which its gradient restricted to the sphere vanishes, and the [[Index of a critical point|index]] of a critical point is the number of negative eigenvalues of its Hessian restricted to the sphere.

```quote
A configuration $\boldsymbol{\sigma}$ of the $p$-spin spherical spin-glass model is a vector of $\mathbb{R}^{N}$ satisfying the spherical constraint

(2.1) $$\frac{1}{N}\sum_{i=1}^{N}\sigma_{i}^{2}=1.$$

Thus the state space of the $p$-spin spherical spin-glass model is $S^{N-1}(\sqrt{N})\subset\mathbb{R}^{N}$, the Euclidean sphere of radius $\sqrt{N}$.

The Hamiltonian of the model is the random function defined on $S^{N-1}(\sqrt{N})$ by

(2.2) $$H_{N,p}(\boldsymbol{\sigma})=\frac{1}{N^{(p-1)/2}}\sum_{i_{1},\dots,i_{p}=1}^{N}J_{i_{1},\dots,i_{p}}\sigma_{i_{1}}\dots\sigma_{i_{p}},\qquad\boldsymbol{\sigma}=(\sigma_{1},\dots,\sigma_{N})\in S^{N-1}(\sqrt{N}),$$

where $J_{i_{1},\dots,i_{p}}$ are independent centered standard Gaussian random variables.

Equivalently, $H_{N,p}$ is the centered Gaussian process on the sphere $S^{N-1}(\sqrt{N})$ whose covariance is given by
```

> [!notation]
> - $\Lambda$ — the dimension of the sphere on which the random function is defined.
> - $D$ — the order of the spin glass: the number of spins in one interaction, which is the degree of the Hamiltonian in the entries of $w$.
> - $J_{i_1\cdots i_D}$ — the random couplings of the Hamiltonian: independent standard normal variables.

## Remarks

- The source of the model is [[auffinger2013random]], which writes the dimension `N` and the order `p`; this wiki writes $\Lambda$ for the dimension, following [[choromanska2015loss]], because $p$ is the number of parameters and $n$ the number of samples. The order is written $D$, because $H$ is the Hessian of the training objective.
- The definition of the index is the one of [[Index of a critical point]], applied to the Hessian restricted to the sphere; a critical point of index $0$ is a local minimum of the Hamiltonian on the sphere.
- The couplings are indexed by an ordered tuple, so the same unordered set of weights appears more than once in the sum; this is the convention of both sources and it is what makes the variance $\Lambda$ rather than a multiple of it.
- The Hamiltonian is the loss of a model in which the parameters are the vector $w$ and nothing else: there is no data, no target and no training algorithm in it. It is a random function whose landscape is studied as it is, not a loss that a run has to reach.

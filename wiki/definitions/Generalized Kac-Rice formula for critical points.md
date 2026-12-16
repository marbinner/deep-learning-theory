---
type: definition
kind: object
summary: The identity that writes the number of critical points of a random field at a given level and index as an integral over the domain of delta functions of the gradient and value weighted by the absolute Hessian determinant.
source: "[[bray2007statistics]]"
locator: "Eq. (2)"
review: draft
---

Let $\mathcal{L}: D \subset \mathbb{R}^p \to \mathbb{R}$ be a smooth random field on an open region $D$ of the parameter space (in the source it is a centred Gaussian field `\phi` on a Euclidean space of dimension `N`), with Hessian $H(\theta) = \nabla_\theta^2 \mathcal{L}(\theta)$ at $\theta \in D$. For a level per parameter $e \in \mathbb{R}$ and an integer $k \ge 0$, let $\mathrm{Crit}(e,k)$ be the number of [[Critical point|critical points]] $\theta \in D$ of $\mathcal{L}$ with $\mathcal{L}(\theta) = p e$ and [[Index of a critical point|index]] $k$. The **generalized Kac-Rice formula** writes it as

$$\mathrm{Crit}(e,k) = \int_D \prod_{j=1}^{p} \delta\bigl(\partial_{\theta_j}\mathcal{L}(\theta)\bigr)\, \lvert\det H(\theta)\rvert\, \delta\bigl(\mathcal{L}(\theta) - p e\bigr)\, \delta\bigl(\operatorname{index}(H(\theta)) - k\bigr)\,\mathrm{d}\theta,$$

where $\delta$ is the Dirac delta at zero.

```quote
For an $N\times N$ matrix $H$ the index of $H$, denoted by ${\cal I}(H)$, is defined as the number of negative eigenvalues of $H$. The number of critical points of energy $E=N\epsilon$ and index $\alpha N$ is given by the generalized Kac-Rice formula
$\displaystyle{\cal N}(\alpha,\epsilon)$
$\displaystyle=$
$\displaystyle\int_{V}d{\bf x}\ \prod_{i=1}^{N}\delta\left(\partial_{i}\phi({\bf x})\right)|\det H({\bf x})|$
(2)
$\displaystyle\delta\left(\phi({\bf x})-N\epsilon\right)\,\delta\left({\cal I}(H({\bf x}))-N\alpha\right),$
where $H({\bf x})$ is the Hessian matrix of the field $\phi$ at the point ${\bf x}$, with elements $H_{ij}({\bf x})=\partial_{i}\partial_{j}\phi({\bf x})$.
```

> [!notation]
> - $D$ — the open region of parameter space on which the random field is defined.
> - $e$ — the value of the field at a critical point divided by $p$, so that the critical value is $pe$.
> - $\mathrm{Crit}(e,k)$ — the number of critical points of $\mathcal{L}$ in $D$ whose value is $pe$ and whose index is $k$.
> - $\delta$ — the Dirac delta at zero: a point mass, not a failure probability.
> - $\operatorname{index}$ — the index of a symmetric matrix: the number of its negative eigenvalues.

## Remarks

- The source writes the field `\phi`, the dimension `N`, the region `V`, the Hessian `H`, the energy per dimension `\epsilon`, the index fraction `\alpha`, the index map `{\cal I}` and the count `{\cal N}`. This wiki writes the field $\mathcal{L}$, the dimension $p$, the region $D$, the index as the integer $k$ rather than the fraction, and the count $\mathrm{Crit}$ because $\mathcal{N}$ is the normal distribution. The source's Hessian is $H$, as in the rest of the wiki.
- The formula is an identity for the random number of critical points, before any expectation is taken. Its expectation is the integral of the expected integrand; [[bray2007statistics]] averages it using the translational invariance of the Gaussian field and the distribution of the Hessian at a point (Eqs. (3)–(7)).
- The source writes the index fraction `\alpha N` in the last delta; here the index is counted, as in [[Index of a critical point]]. Replacing $k$ by `p\alpha` and $pe$ by the source's `E` gives the display above word for word.

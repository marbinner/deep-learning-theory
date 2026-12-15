---
type: assumption
summary: The expected squared norm of a stochastic gradient is at most a constant times the excess of the objective over its minimum.
axis: objective
source: "[[vaswani2019fast]]"
locator: "Section 5, Eqs. (6)-(7)"
review: draft
---

Let the training objective $\mathcal{L}$ have an $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]) and a minimizer $\theta^\star$. With $\ell_z(\theta)$ the loss at the random draw described by the noise variable $z$ and unbiased gradient $\mathbb{E}_z \nabla_\theta \ell_z(\theta) = \nabla_\theta \mathcal{L}(\theta)$, the objective satisfies the **weak growth condition** with constant $\rho$ if, for all $\theta$,

$$\mathbb{E}_z \lVert \nabla_\theta \ell_z(\theta) \rVert^2 \le 2 \rho U \bigl( \mathcal{L}(\theta) - \mathcal{L}(\theta^\star) \bigr).$$

In the finite-sum setting, where $z$ selects one of the $n$ training examples uniformly, this is

$$\frac{1}{n}\sum_{i=1}^{n} \lVert \nabla_\theta \ell_i(\theta) \rVert^2 \le 2 \rho U \bigl( \mathcal{L}(\theta) - \mathcal{L}(\theta^\star) \bigr) \qquad \text{for all } \theta.$$

```quote
In this section, we relax the strong growth condition to a more practical condition which we refer to as the weak growth condition (WGC). Formally, if the function $f(\cdot)$ is $L$-smooth and has a minima at $w^{*}$, then it satisfies the WGC with constant $\rho$, if for all points $w$ and noise random variable $z$,

$\displaystyle\mathbb{E}_{z}\left\|\nabla f(w,z)\right\|^{2}$
$\displaystyle\leq 2\rho L[f(w)-f(w^{*})].$

(6)

Equivalently, in the finite-sum setting,

$\displaystyle\mathbb{E}_{i}\left\|\nabla f_{i}(w)\right\|^{2}$
$\displaystyle\leq 2\rho L[f(w)-f(w^{*})].$

(7)

In the above condition, notice that if $w=w^{*}$, then $\nabla f_{i}(w^{*})=0$ for all points $i$. Thus, the WGC implies the interpolation property explained in Section 2.
```

> [!notation]
> - $\rho$ — the constant of the weak growth condition: the factor in the bound by the excess of the objective over its value at the minimizer.
> - $z$ — the random variable that selects a training example or a noise draw at a step.

## Remarks

- The source writes the objective as `f`, the parameters as `w`, the minimizer as `w^{*}`, the noisy loss as `f(w,z)` and the smoothness constant as `L`; the wiki writes $\mathcal{L}$, $\theta$, $\theta^\star$, $\ell_z$ and $U$.
- At $\theta = \theta^\star$ the right-hand side is zero, so every per-example gradient vanishes at the minimizer. The source observes that the condition therefore implies the interpolation property.
- The source calls this condition weaker than the strong growth condition in Section 5.1 and compares the two there.

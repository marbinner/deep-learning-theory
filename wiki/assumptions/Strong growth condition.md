---
type: assumption
summary: The expected squared norm of a stochastic gradient is bounded by a constant times the squared norm of the full gradient.
axis: objective
source: "[[vaswani2019fast]]"
locator: "Section 2, Eqs. (1)-(2)"
review: draft
---

Let $\ell_z(\theta)$ be the loss at the random draw described by the noise variable $z$, with unbiased stochastic gradient $\mathbb{E}_z \nabla_\theta \ell_z(\theta) = \nabla_\theta \mathcal{L}(\theta)$. The objective satisfies the **strong growth condition** with constant $\rho$ if, for all $\theta$,

$$\mathbb{E}_z \lVert \nabla_\theta \ell_z(\theta) \rVert^2 \le \rho \lVert \nabla_\theta \mathcal{L}(\theta) \rVert^2.$$

In the finite-sum setting, where $z$ selects one of the $n$ training examples uniformly, this is

$$\frac{1}{n}\sum_{i=1}^{n} \lVert \nabla_\theta \ell_i(\theta) \rVert^2 \le \rho \lVert \nabla_\theta \mathcal{L}(\theta) \rVert^2 \qquad \text{for all } \theta.$$

```quote
The strong growth condition (SGC) used connects the rates at which the stochastic gradients shrink relative to the full gradient. Formally, for any point $w$ and the noise random variable $z$, the function $f$ satisfies the strong growth condition with constant $\rho$ if,

$\displaystyle\mathbb{E}_{z}\left\|\nabla f(w,z)\right\|^{2}$
$\displaystyle\leq\rho\left\|\nabla f(w)\right\|^{2}.$

(1)

Equivalently, in the finite-sum setting,

$\displaystyle\mathbb{E}_{i}\left\|\nabla f_{i}(w)\right\|^{2}$
$\displaystyle\leq\rho\left\|\nabla f(w)\right\|^{2}.$

(2)

For this inequality to hold, if $\nabla f(w)=0$, then $\nabla f_{i}(w)=0$ for all $i$. Thus, functions satisfying the SGC necessarily satisfy the above interpolation property. Schmidt and Le Roux’s work [32] derives optimal convergence rates for constant step-size SGD under the above condition for both convex and strongly-convex functions.
```

> [!notation]
> - $\rho$ — the constant of the strong growth condition: how much larger the mean squared stochastic gradient can be than the squared full gradient.
> - $z$ — the random variable that selects a training example or a noise draw at a step.

## Remarks

- The source writes the objective as `f`, the parameters as `w` and the noisy objective as `f(w,z)`; the wiki writes $\mathcal{L}$, $\theta$ and $\ell_z$. The source's smoothness constant `L` is the smoothness constant of [[Lipschitz gradient of the training objective]].
- If $\nabla_\theta \mathcal{L}(\theta) = 0$, the condition forces $\nabla_\theta \ell_z(\theta) = 0$ for every $z$; with non-negative losses that vanish at a fit, this is the interpolation regime.
- The pointwise condition of [[schmidt2013fast]] is [[Uniform strong growth condition|uniform over the examples]] and implies this mean-square condition with $\rho$ equal to the square of its constant.

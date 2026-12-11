---
type: definition
kind: quantity
summary: The derivative of the empirical risk minimizer with respect to the weight of one training example, at zero upweighting.
source: "[[koh2017understanding]]"
locator: "Equation (1); Section 2.1"
review: draft
---

Let $z=(x,y)$ be a training example, let $\mathcal{L}$ be the training objective on the $n$ training examples, and let $\hat\theta$ be a minimizer of it. Upweighting $z$ by $\varepsilon$ replaces the objective by

$$\mathcal{L}_\varepsilon(\theta) := \mathcal{L}(\theta) + \varepsilon\,\ell\bigl(f(x;\theta), y\bigr),$$

whose minimizer is written $\hat\theta_\varepsilon$. The **influence of the training example $z$ on the parameters** is the derivative of that minimizer at zero upweighting,

$$\mathcal{I}(z) := \left.\frac{\mathrm{d}\hat\theta_\varepsilon}{\mathrm{d}\varepsilon}\right|_{\varepsilon=0}.$$

```quote
Fortunately, influence functions give us an efficient approximation. The idea
is to compute the parameter change if $z$ were upweighted by some small
$\epsilon$, giving us new parameters $\hat{\theta}_{\epsilon,z}\stackrel{{\scriptstyle\rm def}}{{=}}\arg\min_{\theta\in\Theta}\frac{1}{n}\sum_{i=1}^{n}L(z_{i},\theta)+\epsilon L(z,\theta)$. A classic result (Cook & Weisberg, 1982) tells us
that the influence of upweighting $z$ on the parameters $\hat{\theta}$ is given
by

$\displaystyle\mathcal{I}_{\text{up,params}}(z)$
$\displaystyle\stackrel{{\scriptstyle\rm def}}{{=}}\frac{d\hat{\theta}_{\epsilon,z}}{d\epsilon}\Bigr|_{\epsilon=0}=-H_{\hat{\theta}}^{-1}\ \nabla_{\theta}L(z,\hat{\theta}),$

(1)

where $H_{\hat{\theta}}\stackrel{{\scriptstyle\rm def}}{{=}}\frac{1}{n}\sum_{i=1}^{n}\nabla^{2}_{\theta}L(z_{i},\hat{\theta})$ is the Hessian and is positive definite (PD) by assumption.
```

> [!notation]
> - $z$ — a training or test example: the pair $(x, y)$.
> - $\varepsilon$ — the amount by which one training example is upweighted in the training objective; at $\varepsilon = 0$ the example has its original weight.
> - $\hat\theta_\varepsilon$ — the minimizer of $\mathcal{L}_\varepsilon$.
> - $\mathcal{I}$ — the influence of a training example on the parameters of the model.

## Remarks

- The source writes the loss of an example as `L(z,\theta)` and the objective as `R(\theta)`; this wiki writes $\ell(f(x;\theta), y)$ and $\mathcal{L}(\theta)$.
- The source writes the upweighted minimizer as `\hat{\theta}_{\epsilon,z}`; this wiki writes $\hat\theta_\varepsilon$ and names the example in the text.
- Removing an example is the case $\varepsilon = -1/n$, since the objective is an average over $n$ examples (see [[The change in parameters from removing an example is linear in its influence]]).
- The definition asks only that the derivative exist. [[Upweighting a training example moves the minimizer by its influence function]] gives its value under differentiability and strong convexity.
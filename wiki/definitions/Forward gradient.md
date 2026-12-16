---
type: definition
kind: object
summary: An unbiased directional estimator of the gradient of an objective, formed by projecting the gradient onto a random direction and rescaling along that direction.
axis: algorithm
source: "[[baydin2022gradients]]"
locator: "Section 3.1, Definition 1"
review: draft
---

The **forward gradient** of an objective $\mathcal{L}$ at $\theta\in\mathbb{R}^p$ is the random vector

$$\hat g(\theta) = \bigl(\nabla_\theta \mathcal{L}(\theta)^\top v\bigr)v,$$

where $v\in\mathbb{R}^p$ is a perturbation vector whose entries are independent, have zero mean and have unit variance, and $\nabla_\theta \mathcal{L}(\theta)^\top v$ is a directional derivative computed in a single forward pass.

> [!notation]
> - $\hat g(\theta)$ — the forward-gradient estimator of the gradient at $\theta$.
> - $v$ — the random perturbation vector, with independent entries of zero mean and unit variance.

```quote
#### Definition 1 .

Given a function $f:\mathbb{R}^{n}\to\mathbb{R}$, we define the “forward gradient” $\bm{g}:\mathbb{R}^{n}\to\mathbb{R}^{n}$ as

$\displaystyle\bm{g}(\bm{\theta})$
$\displaystyle=\left(\nabla f(\bm{\theta})\cdot\bm{v}\right)\bm{v}\;,$

(1)

where $\bm{\theta}\in\mathbb{R}^{n}$ is the point at which we are evaluating the gradient, $\bm{v}\in\mathbb{R}^{n}$ is a perturbation vector taken as a multivariate random variable $\bm{v}\sim p(\bm{v})$  such that $\bm{v}$’s scalar components $v_{i}$ are independent and have zero mean and unit variance for all $i$, and $\nabla f(\bm{\theta})\cdot\bm{v}\in\mathbb{R}$ is the directional derivative of $f$ at point $\bm{\theta}$ in direction $\bm{v}$.
```

## Remarks

- The source writes the objective as $f$ and its argument as `\bm{\theta}`; this wiki writes the objective $\mathcal{L}$ and the forward-gradient estimator $\hat g$.
- The estimator is a rank-one random matrix applied to the true gradient: it keeps the component of the gradient along $v$ and discards the rest. [[The forward gradient is an unbiased gradient estimator]] states its mean.

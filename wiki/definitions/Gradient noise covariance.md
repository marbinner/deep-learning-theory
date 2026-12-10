---
type: definition
kind: quantity
summary: The covariance of the gradient of one training example around the full gradient, the quantity that sets the noise term of the stochastic modified equation.
source: "[[li2017stochastic]]"
locator: "Eq. (4)"
review: draft
---

Let the training objective be $\mathcal{L}(\theta)=\frac{1}{n}\sum_{i=1}^{n}\ell_i(\theta)$, where $\ell_i$ is the loss on training example $i$ and $\theta\in\mathbb{R}^p$ are the parameters. The **gradient noise covariance** at $\theta$ is

$$C(\theta)=\frac{1}{n}\sum_{i=1}^{n}\bigl(\nabla_\theta\mathcal{L}(\theta)-\nabla_\theta\ell_i(\theta)\bigr)\bigl(\nabla_\theta\mathcal{L}(\theta)-\nabla_\theta\ell_i(\theta)\bigr)^\top .$$

A batch of $B$ examples drawn uniformly and independently has a stochastic gradient whose covariance at $\theta$ is $C(\theta)/B$.

> [!notation]
> - $C(\theta)$ — the gradient noise covariance: the covariance of the gradient of one training example around the full gradient.

```quote
Conditioned on $x_{k}$, $V_{k}$ has mean 0 and covariance matrix $\eta\Sigma(x_{k})$ with

$$\Sigma(x)=\frac{1}{n}\sum_{i=1}^{n}(\nabla f(x)-\nabla f_{i}(x))(\nabla f(x)-\nabla f_{i}(x))^{T}.$$
```

## Remarks

- The source writes the parameters as `x`, the objective as `f`, its per-example terms as `f_i` and the covariance as `$\Sigma$`; they are $\theta$, $\mathcal{L}$, $\ell_i$ and $C$ here. The wiki's $\Sigma$ is the covariance of the inputs.
- The source defines the covariance for a gradient drawn from one example, and its `V_k` carries a factor $\eta$; the covariance of the gradient itself is the matrix above, without the learning rate.
- The wiki defines the same object for a batch of size $B$ as $C(\theta)/B$, because the batch average of $B$ independent per-example gradients has covariance divided by $B$. [[mandt2017stochastic]] writes the covariance of the batch gradient as $C(\theta)/S$, with `S` the batch size.

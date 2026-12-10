---
type: definition
kind: object
aliases: [Stochastic quadratic problem, sQP]
summary: A quadratic loss whose data are Gaussian around its minimizer, so that the stochastic gradient is Gaussian with a covariance that grows with the curvature.
axis: [data, target, objective, algorithm]
models: ["[[Quadratic models of training]]"]
source: "[[balles2018dissecting]]"
locator: "Section 2, Model Problem"
review: draft
---

A **stochastic quadratic problem** has the loss on one example

$$\ell(\theta; x) = \frac{1}{2} (\theta - x)^\top Q (\theta - x),$$

with $Q$ a symmetric positive definite matrix, and its data drawn around a point $x^\star$ with isotropic Gaussian noise:

$$x \sim \mathcal{N}(x^\star, \tau^2 I), \qquad \tau > 0 .$$

The data point $x$ is also the target: the loss asks the parameters to reproduce it, so there is no label separate from the input. The objective is then

$$\mathcal{L}(\theta) = \mathbb{E}_x[\ell(\theta; x)] = \frac{1}{2} (\theta - x^\star)^\top Q (\theta - x^\star) + \frac{\tau^2}{2} \operatorname{tr}(Q),$$

with gradient $\nabla_\theta \mathcal{L}(\theta) = Q(\theta - x^\star)$, and the stochastic gradient of one example is

$$\zeta(\theta) = Q(\theta - x) \sim \mathcal{N}\bigl( \nabla_\theta \mathcal{L}(\theta), \tau^2 Q Q \bigr).$$

The noise of the gradient is thus not isotropic: it is shaped by the same matrix as the curvature, and its size in coordinate $i$ grows with the curvature in the directions that reach that coordinate.

```quote
#### Model Problem (Stochastic Quadratic Problem, sQP) .

Consider the loss function $\ell(\theta;x)=0.5\,(\theta-x)^{T}Q(\theta-x)$ with a symmetric positive definite matrix $Q\in\mathbb{R}^{d\times d}$ and “data” coming from the distribution $x\sim\mathcal{N}(x^{\ast},\nu^{2}I)$ with $\nu\in\mathbb{R}_{+}$. The objective $\mathcal{L}(\theta)=\mathbf{E}_{x}[\ell(\theta;x)]$ evaluates to

$$\begin{split}\mathcal{L}(\theta)=\frac{1}{2}(\theta-x^{\ast})^{T}Q(\theta-x^{\ast})+\frac{\nu^{2}}{2}\tr(Q),\end{split}$$

(11)

with $\nabla\mathcal{L}(\theta)=Q(\theta-x^{\ast})$. Stochastic gradients are given by $g(\theta)=Q(\theta-x)\sim\mathcal{N}(\nabla\mathcal{L}(\theta),\nu^{2}QQ)$.
```

> [!notation]
> - $Q$ — the symmetric positive definite matrix of the quadratic loss: its curvature.
> - $\tau$ — the standard deviation of the data around the point $x^\star$.
> - $\zeta(\theta)$ — the stochastic gradient of one example at the parameters $\theta$.

## Remarks

- The source writes the parameters as `\theta`, the point the data are centred on as `x^{\ast}`, the noise scale as `\nu` and the stochastic gradient as `g(\theta)`; this note writes $\tau$ for the noise scale and $\zeta(\theta)$ for the stochastic gradient, and the objective as $\mathcal{L}$, as the [[Notation]] does.
- This is the smallest model in which the direction of a sign step can be compared with the direction of a gradient step analytically: the stochastic gradient is Gaussian, so the probability that each of its signs is correct has a closed form, and the expected change of the objective over one step can be computed (Appendix B.2 of the source).
- The minimum of the objective is at $x^\star$ up to the constant $\frac{\tau^2}{2}\operatorname{tr}(Q)$, which does not depend on $\theta$. The source compares update directions at a point $\theta$, not along a trajectory, so the model is a local model of one step.

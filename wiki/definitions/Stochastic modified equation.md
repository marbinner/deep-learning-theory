---
type: definition
kind: object
summary: The stochastic differential equation whose drift is the gradient of the loss plus a correction of order learning rate and whose noise covariance per unit time is the learning rate times the gradient noise covariance.
source: "[[li2017stochastic]]"
locator: "Eq. (56)"
review: draft
---

Let [[Stochastic gradient descent (definition)|stochastic gradient descent]] run with learning rate $\eta$ on the objective $\mathcal{L}$, and let $C$ be the [[gradient noise covariance]]. For $\alpha\in\{1,2\}$, the **order-$\alpha$ stochastic modified equation** is the stochastic differential equation

$$d\tilde\theta_t=-\nabla_\theta\Bigl(\mathcal{L}(\tilde\theta_t)+\frac{\alpha-1}{4}\eta\lVert\nabla_\theta\mathcal{L}(\tilde\theta_t)\rVert^2\Bigr)dt+\bigl(\eta C(\tilde\theta_t)\bigr)^{1/2}dZ_t,\qquad \tilde\theta_0=\theta_0,$$

where $Z_t$ is a standard Wiener process and $\tilde\theta_t$ is the continuous-time process that approximates the iterates at $t=k\eta$. At $\alpha=1$ the drift is $-\nabla_\theta\mathcal{L}$ and the noise coefficient is $(\eta C)^{1/2}$; at $\alpha=2$ the drift is $-\nabla_\theta\bigl(\mathcal{L}+\frac{\eta}{4}\lVert\nabla_\theta\mathcal{L}\rVert^2\bigr)$.

> [!notation]
> - $\tilde\theta_t$ — the continuous-time process that the stochastic modified equation defines, an approximation to the SGD iterates at time $t=k\eta$.
> - $\alpha$ — the order of the approximation, $1$ or $2$.
> - $Z_t$ — a standard Wiener process in $p$ dimensions.

```quote
Let $\alpha\in\{1,2\}$, $0<\eta<1$, $T>0$ and set $N=\lfloor T/\eta\rfloor$. Let $x_{k}\in\mathbb{R^{d}}$, $0\leq k\leq N$ denote a sequence of SGD iterations defined by (2). Define $X_{t}\in\mathbb{R}^{d}$ as the stochastic process satisfying the SDE

$$dX_{t}=-\nabla(f(X_{t})+\frac{1}{4}(\alpha-1)\eta|\nabla f(X_{t})|^{2})dt+(\eta\Sigma(X_{t}))^{\frac{1}{2}}dW_{t}$$

(56)

$X_{0}=x_{0}$ and $\Sigma(x)=\frac{1}{n}\sum_{i=1}^{n}(\nabla f(x)-\nabla f_{i}(x))(\nabla f(x)-\nabla f_{i}(x))^{T}$.
```

## Remarks

- The source calls the equation the stochastic modified equation and writes the process as `$X_t$`, the parameters as `x`, the objective as `f` and the gradient noise covariance as `$\Sigma$`; they are $\tilde\theta_t$, $\theta$, $\mathcal{L}$ and $C$ here.
- The second-order equation is the first-order one with the drift of the modified objective $\mathcal{L}+\frac{\eta}{4}\lVert\nabla_\theta\mathcal{L}\rVert^2$. The correction is the same as the one that backward error analysis gives for gradient descent, with the gradient noise added.
- The equation is a continuous-time model of the iterates, not a limit of them: at every finite learning rate it differs from the iteration, and the next note says in what sense it is close.

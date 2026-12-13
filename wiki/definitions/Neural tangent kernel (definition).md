---
type: definition
kind: object
summary: The kernel that pairs two inputs by the inner product of the gradients of a network's output with respect to its parameters.
source: "[[jacot2018neural]]"
locator: "Section 4"
review: draft
---

Let a network compute $f(x; \theta)$ with parameters $\theta \in \mathbb{R}^p$. The **neural tangent kernel** at parameters $\theta_t$ is the kernel

$$\hat\Theta_t(x, x') = \nabla_\theta f(x; \theta_t)^\top \nabla_\theta f(x'; \theta_t),$$

where $\hat\Theta_t(X, X)$ is the $n \times n$ matrix of its values on the training inputs. In the limit of [[wide hidden layers]], and for a training direction whose integral stays stochastically bounded, the random kernel $\hat\Theta_t$ tends to a deterministic kernel $\Theta(x, x')$, the limiting neural tangent kernel (Theorems 1 and 2 of the source).

```quote
For ANNs trained using gradient descent on the composition $C\circ F^{(L)}$, the situation is very similar to that studied in the Section 3.1. During training, the network function $f_{\theta}$ evolves along the (negative) kernel gradient [...] with respect to the neural tangent kernel (NTK)

$\displaystyle\Theta^{(L)}(\theta)$
$\displaystyle=\sum_{p=1}^{P}\partial_{\theta_{p}}F^{(L)}(\theta)\otimes\partial_{\theta_{p}}F^{(L)}(\theta).$

However, in contrast to $F^{lin}$, the realization function $F^{(L)}$ of ANNs is not linear. As a consequence, the derivatives $\partial_{\theta_{p}}F^{(L)}(\theta)$ and the neural tangent kernel depend on the parameters $\theta$. The NTK is therefore random at initialization and varies during training, which makes the analysis of the convergence of $f_{\theta}$ more delicate.

In the next subsections, we show that, in the infinite-width limit, the NTK becomes deterministic at initialization and stays constant during training.
```

## Remarks

- The source defines a matrix-valued kernel for a network with several outputs: it sums the outer products of the derivatives of the realization function over all parameters. The source writes `F` for the realization function and `\Theta^{(L)}` for the kernel of the depth-$L$ network. The form above is the scalar-output case this page uses.
- The kernel depends on the parameters only through the gradients of the output, so it is random at initialization and it changes during training at finite width.

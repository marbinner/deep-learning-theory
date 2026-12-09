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

where $\hat\Theta_t(X, X)$ is the $n \times n$ matrix of its values on the training inputs. In the limit of [[wide hidden layers]] the random kernel $\hat\Theta_t$ tends to a deterministic kernel $\Theta(x, x')$, the limiting neural tangent kernel.

## Remarks

- The source defines a matrix-valued kernel for a network with several outputs: it sums the outer products of the derivatives of the realization function over all parameters. The source writes `F` for the realization function and `\Theta^{(L)}` for the kernel of the depth-$L$ network. The form above is the scalar-output case this page uses.
- The kernel depends on the parameters only through the gradients of the output, so it is random at initialization and it changes during training at finite width.

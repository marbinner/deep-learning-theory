---
type: definition
kind: procedure
summary: The online algorithm that at each step moves the parameters against the gradient of the current loss and projects back onto the feasible set.
axis: algorithm
source: "[[orabona2019online]]"
locator: "Section 2.1.2, Algorithm 1"
review: draft
---

**Online gradient descent** (or projected online gradient descent) is the online procedure that starts from a point $\theta_1$ in the feasible set $\mathcal{C}$ and, at each step $t$, after the loss $\ell_t$ is revealed, computes a gradient or subgradient $g_t$ of $\ell_t$ at $\theta_t$ and sets

$$\theta_{t+1} = \Pi_{\mathcal{C}}\bigl(\theta_t - \eta_t g_t\bigr) = \arg\min_{\theta \in \mathcal{C}} \lVert \theta_t - \eta_t g_t - \theta \rVert_2 ,$$

where $\Pi_{\mathcal{C}}$ is the Euclidean projection onto $\mathcal{C}$ and $\eta_t > 0$ is the learning rate at step $t$. With differentiable losses $g_t = \nabla \ell_t(\theta_t)$, which is Algorithm 1 of the source; replacing the gradient by a subgradient gives projected online subgradient descent. Unlike [[Stochastic gradient descent (definition)|stochastic gradient descent]], the loss functions are arbitrary and need not be drawn from a fixed distribution.

```quote
The strategy is called Projected Online Gradient Descent, or just Online Gradient Descent, see Algorithm 1. It consists in updating the prediction of the algorithm at each time step moving in the negative direction of the gradient of the loss received and projecting back onto the feasible set. Some might see that this algorithm is similar to Stochastic Gradient Descent, but it is not the same thing: here the loss functions are different at each step and they are not drawn from a fixed distribution but adversarially chosen. We will later see that Online Gradient Descent can also be used as Stochastic Gradient Descent.
```

> [!notation]
> - $\mathcal{C}$ — the feasible set of the online problem.
> - $\Pi_{\mathcal{C}}$ — the Euclidean projection onto $\mathcal{C}$: $\Pi_{\mathcal{C}}(y) = \arg\min_{\theta \in \mathcal{C}} \lVert y - \theta \rVert_2$.
> - $g_t$ — a gradient or subgradient of the loss $\ell_t$ at the current point.
> - $T$ — the number of steps of the run.
> - $D$ — the diameter of the feasible set: an upper bound on the distance between any two of its points.
> - $G$ — the bound on the norm of the gradient or subgradient of every online loss.

## Remarks

- The source writes the parameters as `x_t`, the feasible set as `V` and its Algorithm 1 assumes losses differentiable in an open set containing the feasible set; this note writes $\theta_t$ and $\mathcal{C}$, as the wiki does for parameters and the feasible set, and Section 2.2 of the source replaces the gradient by a subgradient.
- The source's definition is one step of an online algorithm: the next loss is unknown when $\theta_t$ is chosen, so the projection only uses the loss just revealed.
- A fixed learning-rate schedule, such as $\eta_t = D/(G\sqrt{t})$, is a separate choice of the algorithm; the definition itself allows any positive $\eta_t$.

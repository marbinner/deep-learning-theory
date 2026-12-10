---
type: definition
kind: procedure
summary: A quasi-Newton root-finding method that solves the equilibrium equation of a deep equilibrium model with low-rank updates of an approximate inverse Jacobian.
axis: algorithm
source: "[[bai2019deep]]"
locator: "Section 3.1.1 and Section 3.1.3, Eq. (6) and Eq. (10)"
review: draft
---

**Broyden's method for a fixed point** solves the equilibrium equation

$$g_\theta(z; x) = f_\theta(z; x) - z = 0$$

by the quasi-Newton iteration $z^{[i+1]} = z^{[i]} - \alpha M^{[i]} g_\theta(z^{[i]}; x)$, where $\alpha$ is a step size and $M^{[i]}$ approximates the inverse Jacobian of $g_\theta$ at $z^{[i]}$. The approximation is updated at each step by a low-rank correction, so that no inverse Jacobian is computed or stored. The iteration stops when the norm of $g_\theta$ falls below a tolerance $\varepsilon$ or when a maximum number of iterations is reached.

> [!notation]
> - $z$ — the hidden state of the equilibrium layer; $z^\star$ is its value at the fixed point.
> - $g_\theta$ — the residual of the equilibrium equation, $g_\theta(z; x) = f_\theta(z; x) - z$.
> - $M^{[i]}$ — the approximation to the inverse Jacobian of $g_\theta$ at the $i$-th iterate.
> - $\alpha$ — the step size of the quasi-Newton update.
> - $\varepsilon$ — the tolerance on the residual at which the iteration stops.

```quote
One challenge of enforcing the forward and backward passes described in Sections 3.1.1 and 3.1.2 is the cost of computing the exact inverse Jacobian $J_{g_{\theta}}^{-1}$ at every intermediate Newton iteration. We propose to address this using Broyden’s method [10], a quasi-Newton approach that makes low-rank updates to approximate $J_{g_{\theta}}^{-1}$ via the Sherman-Morrison formula [42]:
```

## Remarks

- The source uses the same method for the backward pass, solving the linear system of Eq. (11) by Broyden iterations rather than by an explicit inverse.
- The source writes the approximate inverse Jacobian as `B_{g_\theta}`, which is the batch size in this wiki, so this note writes $M^{[i]}$.
- The tolerance and the iteration limit are hyperparameters of the run, not parts of the method; the source sets them separately for training and inference (Section 5, "Setting").

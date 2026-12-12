---
type: definition
kind: procedure
axis: algorithm
summary: The second-order iteration that rescales the gradient along each eigen-direction of the Hessian by the inverse of the absolute eigenvalue, so that a direction of negative curvature repels rather than attracts.
source: "[[dauphin2014identifying]]"
locator: "Section 6"
review: draft
---

**Saddle-free Newton method** (SFN) is the second-order iteration

$$\theta_{t+1} = \theta_t - \eta \, \lvert H(\theta_t)\rvert^{-1} \nabla_\theta \mathcal{L}(\theta_t),$$

where $\mathcal{L}$ is the training objective, $H(\theta_t)$ is its Hessian at the parameters $\theta_t$, $\lvert H\rvert$ is the matrix obtained from $H$ by taking the absolute value of each eigenvalue and leaving its eigenvectors unchanged, and $\eta > 0$ is a step size. Along an eigen-direction of the Hessian with eigenvalue $\lambda$, the component of the step is $-\eta$ times the derivative of $\mathcal{L}$ in that direction divided by $\lvert\lambda\rvert$: its sign is the sign of the negative gradient in that direction, but its length is set by the absolute curvature, so that a direction of negative curvature is followed rather than avoided. When the Hessian is positive definite the iteration coincides with [[Newton's method]]; when it has negative eigenvalues, a saddle point is a repeller rather than an attractor.

```quote
The analysis of optimization algorithms near
saddle points discussed in Sec. 4 suggests a simple heuristic solution: rescale
the gradient along each eigen-direction $\mathbf{e}_{i}$ by $1/|\lambda_{i}|$. This achieves the same
optimal rescaling as the Newton method, while preserving the sign of the
gradient, thereby turning saddle points into repellers, not attractors, of the learning
dynamics.
```

## Remarks

- The source writes the objective as `f`, the parameters as `\theta` and the Hessian as `\partial^2 f/\partial\theta^2`; the wiki writes $\mathcal{L}$, $\theta_t$ and $H$. The source's `\mathbf{e}_i` is the eigenvector of the $i$-th eigenvalue and `\lambda_i` that eigenvalue.
- The exact iteration is what the source calls the saddle-free Newton method. Its Algorithm 1 is an approximation that works in a $k$-dimensional Krylov subspace, adds a damping term $\lambda I$ to $\lvert H\rvert$, and chooses the damping by a line search (Appendix E).
- The method is a training algorithm, not a search for critical points: the MNIST network of [[Critical points found in trained networks lie on a curve of index against error]] was trained by the saddle-free Newton method, and [[Newton's method]] was then used to find nearby critical points.

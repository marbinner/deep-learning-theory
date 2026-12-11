---
type: assumption
summary: Every output of the model, its gradient and its Hessian are Lipschitz in the parameters, with one constant for all training examples.
axis: architecture
source: "[[damian2021label]]"
locator: "Assumption 1"
review: draft
---

For every training input $x_i$, the model's output $f(x_i;\theta)$ is Lipschitz in the parameters, its gradient $\nabla_\theta f(x_i;\theta)$ is Lipschitz, and its Hessian $\nabla_\theta^2 f(x_i;\theta)$ is Lipschitz, with the same constants for all $i$ and with respect to the Euclidean norm. This is smoothness of the network as a function of its parameters, strong enough for a second-order Taylor expansion of the gradient of the training objective.

```quote
We assume that each $f_{i}$ is $\ell_{f}$-Lipschitz, $\nabla f_{i}$ is $\rho_{f}$-Lipschitz, and $\nabla^{2}f_{i}$ is $\kappa_{f}$-Lipschitz with respect to $\|\cdot\|_{2}$ for $i=1,\ldots,n$.
```

## Remarks

- The condition is on the architecture and not on the data: it bounds how fast the network's output can change when its weights change. A network with an unsmoothed rectified linear activation may not meet it, as the source notes in its limitations; a smooth activation such as [[Softplus]] or SiLU does.
- The source defines `ℓ = ℓ_f^2` as an upper bound on the largest eigenvalue of the Hessian of the squared-loss objective at a global minimizer. That quantity is used in the learning-rate condition, not in this one.
- The theorem that uses this condition hides the polynomial dependence on the three Lipschitz constants, together with that on the other quantities of the setup, in its $O(\cdot)$.
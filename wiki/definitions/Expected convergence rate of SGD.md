---
type: definition
kind: quantity
summary: The expected decrease, in one SGD step, of the squared distance from the current parameters to the optimal ones, conditioned on the difficulty of the sampled example.
source: "[[weinshall2020theory]]"
locator: "Section 3.1, Eq. (8)"
review: draft
---

The **expected convergence rate** of stochastic gradient descent at step $t$, for a fixed [[Ideal difficulty score|ideal difficulty score]] $\Psi$, is the expected decrease in the squared distance from the current parameters to the optimal parameters:

$$\Delta(\Psi) = \mathbb{E}\left[ \lVert \theta_t - \theta^\star \rVert^2 - \lVert \theta_{t+1} - \theta^\star \rVert^2 \mid \Psi \right],$$

where the expectation is over the training example drawn at step $t$, conditioned on its difficulty score, and $\theta^\star$ is the parameter vector of the optimal hypothesis. A larger $\Delta$ means that the step is expected to move the parameters closer to the optimum.

```quote
Let $\Delta(\Psi)$ denote the expected convergence rate at time $t$, given fixed difficulty score $\Psi$. [...]
```

> [!notation]
> - $\Delta$ — the expected convergence rate: the expected decrease in the squared distance to the optimal parameters in one step.

## Remarks

- The paper writes the optimal parameters as `w̄`; for linear regression they are the coefficient vector of the optimal linear hypothesis, which [[Symmetric data distribution at fixed difficulty]] writes $w^\star$.
- The rate can be negative: a step can be expected to move away from the optimum. The theorem about it is a statement about how the rate changes with difficulty, not about its sign.
- The quantity is defined for one step. A curriculum that samples easy examples for many steps changes the sequence of these rates, not the definition of any one of them.

---
type: assumption
axis: algorithm
summary: Gradient descent on the population loss trains the first attention layer alone for a set number of steps, then freezes it and trains the second layer alone until a set step.
source: "[[nichani2024transformers]]"
locator: "Section 4.1, Algorithm 1"
implies: ["[[Exact gradients of the population loss on a sequence task]]"]
review: draft
---

[[Two attention layers reduced to a position matrix and a token matrix|Two attention layers with a position matrix and a token matrix]] are trained in two stages, with the gradient of the population loss in both.

1. The position matrix $A^{(1)}$ takes $\tau_1$ steps of gradient descent with learning rate $\eta_1$, while the token matrix stays at its start.
2. The token matrix $A^{(2)}$ takes $\tau_2$ steps with learning rate $\eta_2$, while the position matrix stays where the first stage left it.

The learning rates and the numbers of steps are chosen for the theorem that uses the condition.

```quote
Our training algorithm is stage-wise gradient descent on the population loss (18) using the reduced model (17). [...] The first stage is gradient descent on $A^{(1)}$ with learning rate $\eta_{1}$ for $\tau_{1}$ timesteps. The second stage is gradient descent on $A^{(2)}$ with learning rate $\eta_{2}$ for $\tau_{2}$ timesteps.
```

> [!notation]
> - $\eta_1$ — the learning rate of the first stage; $\eta_2$ is that of the second.
> - $\tau$ — a number of steps of gradient descent.
> - $\tau_1$ — the number of steps of the first stage; $\tau_2$ is that of the second.

## Remarks

- The order in which the two layers learn is imposed here. When all weights are trained together, the order is something to be found out.

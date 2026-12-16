---
type: definition
kind: quantity
summary: The norm of the expected temporal-difference update of a value function's parameters, the objective minimized by in-context temporal-difference parameters.
source: "[[wang2025towards]]"
locator: "Section 3.1 and Section 5, Eq. (10)"
review: draft
---

The **norm of expected update loss** (NEU loss) of parameters $\theta$ is

$$J(\theta) \doteq \lVert \Delta^{\mathrm{TD}}(\theta)\rVert_1,$$

where $\Delta^{\mathrm{TD}}(\theta)$ is the expected temporal-difference update of the parameters, averaged over the query state drawn from the stationary distribution, its next state, the transition probabilities and the reward functions. The loss is the norm of the expected update, not the expected norm of a single update; it is the objective of gradient temporal-difference methods.

```quote
The norm of the expected update (NEU) loss is an objective that gradient TD methods (Sutton et al., 2008; Sutton et al., 2009) optimize.
While it was originally defined exclusively for linear function approximation,
we generalize it in our work to arbitrary function approximation.
[...]
This motivates us to consider the Norm of Expected Update (NEU) loss, defined as
$J(\theta)\doteq\norm{\Delta^\td(\theta)}_{1}$.
```

> [!notation]
> - $J(\theta)$ — the norm of expected update loss at parameters $\theta$; the source writes it `J(\theta)`.
> - $\Delta^{\mathrm{TD}}(\theta)$ — the expected temporal-difference update of the parameters at $\theta$, defined in the source's Eq. (10); the source writes it `\Delta^{\text{TD}}(\theta)`.

## Remarks

- The source writes the loss with the norm `\norm{\Delta^\td(\theta)}_{1}`; this note writes $\lVert \Delta^{\mathrm{TD}}(\theta)\rVert_1$, the $\ell_1$ norm of the expected update vector.
- The expected update averages over the query state from the stationary distribution of the chain, over its next state, over the transition-probability distribution and over the reward-function distribution (source Eq. (10)). Those distributions are defined in the source's Section 5.
- The source says the loss was originally defined for linear function approximation and generalizes it to arbitrary function approximation.

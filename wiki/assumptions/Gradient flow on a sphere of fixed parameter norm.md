---
type: assumption
summary: The parameters follow the part of the negative gradient that is tangent to a sphere about the origin, so their norm keeps the value it is held at.
axis: algorithm
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Grokking]]"]
review: draft
---

The parameters $\theta$ start on the sphere of radius $r>0$ about the origin and follow [[Gradient flow (definition)|gradient flow]] on the training objective with the radial part of the gradient removed,

$$\frac{\mathrm{d}\theta_t}{\mathrm{d}t} = -\left(I_p - \frac{\theta_t\theta_t^\top}{r^2}\right)\nabla_\theta\mathcal{L}(\theta_t), \qquad \lVert\theta_0\rVert = r .$$

The norm $\lVert\theta_t\rVert$ is then $r$ at all times.

> [!notation]
> - $r$ — the norm at which the parameters are held.

## Remarks

- This is the limit of small steps of gradient descent that rescales all parameters by one factor after each step so that their norm returns to $r$. [[liu2022omnigrok]] trains at a constant norm by such a rescaling. [[khanh2026weightnorm]] holds the norm of a network that has fitted its training set in a similar way, by rescaling its weight matrices and not its biases: see [[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm]]. Both take the steps with an adaptive optimizer, which this condition does not cover.
- To take the component along the parameters out of the gradient is also the method of [[prieto2025grokking]] (Definition 7), for optimizers with finite steps. There the norm is not held: a step along the tangent raises it a little.
- [[banburski2019theory]] (Section 4.2) study such a flow with the norm of each layer held, and not that of all parameters together.
- A penalty $\frac\lambda2\lVert\theta\rVert^2$ on the objective changes nothing here, because its gradient is along the parameters and is removed.

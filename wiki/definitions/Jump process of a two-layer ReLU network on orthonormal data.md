---
type: definition
kind: procedure
summary: A recursion that computes, from the data and the initial directions of the units, in which order and at which times the units of a two-layer ReLU network leave zero.
source: "[[town2026mildly]]"
locator: "Algorithm 1, Section 3"
models: ["[[Two-layer network]]"]
review: draft
---

Take a [[Two-layer ReLU network with an unnormalized readout|two-layer ReLU network with an unnormalized readout]] and training inputs that are [[Orthogonal unit training inputs|orthogonal unit vectors]]. The **jump process** is a piecewise-constant path $\bar\theta(t)$ in the space of its parameters. It describes training on the loss $\frac{1}{2n} \sum_{i=1}^{n} (f(x_i;\theta) - y_i)^2$ with labels $y_i$, whose factor $1/n$ sets the unit of time. A recursion computes it from the data and from the parameters $w_j(0)$ and $V_j(0)$ at initialization. Only the signs of $w_j(0)^\top x_i$ and of $V_j(0)$ matter.

Unit $j$ can fit the examples in the set $\mathcal{A}_j$ of those $i$ with $w_j(0)^\top x_i > 0$ and with a label $y_i$ of the sign of $V_j(0)$. At the start no unit is switched on, the set of unfitted examples is $\mathcal{U}_0 = \{1, \dots, n\}$, and every unit has the exponent $\kappa_j = -1$. The jump times are $t_1 < t_2 < \dots$ and the start is $t_0 = 0$. For $k = 0, 1, \dots$, as long as a unit that is off can fit an example in $\mathcal{U}_k$:

1. Each unit $j$ that is off gets the pull
$$G_{k,j} = \frac{1}{n} \sum_{i \in \mathcal{A}_j \cap \mathcal{U}_k} y_i x_i .$$
2. The exponent of each such unit rises at the rate $\lVert G_{k,j} \rVert$. The first one to reach zero is switched on, at the time
$$t_{k+1} = t_k + \min_j \frac{-\kappa_j}{\lVert G_{k,j} \rVert} ,$$
where the minimum is over the units that are off and have a pull that is not zero.
3. The exponents of the other units keep the value that they have reached. The examples in $\mathcal{A}_j$ of the new unit $j$ are now fitted, and $\mathcal{U}_{k+1}$ is $\mathcal{U}_k$ without them.

In the process a unit that is off is zero. A unit $j$ that was switched on at the time $t_{k+1}$ has the parameters
$$|V_j| = \lVert w_j \rVert = \lVert n G_{k,j} \rVert^{1/2}, \qquad V_j w_j = n G_{k,j} ,$$
from then on and for all later times. The process stays at its last value for ever.

```quote
Consequently, $\widetilde{\ell}_{j}$ converges to a piecewise affine process $\ell_{j}^{\circ}$ that starts at $-1$, owing to our initialization choice, and is defined recursively by: [...] Moreover, the next jump happens as soon as one unfitted neuron becomes non-zero (in the limit $\alpha\to 0$). With our reparameterization, this occurs as soon as $\ell_{j}^{\circ}(t)\geq 0$ for some unfitted neuron. [...] during this instantaneous jump, only the neuron $(w_{j_{\star}^{(k)}}^{\circ},a_{j_{\star}^{(k)}}^{\circ})$ of the limit process undergoes a change: it jumps from $\mathbf{0}$ to the value minimizing the new training loss over this single neuron
```

> [!notation]
> - $\bar\theta$ — the jump process, a path in the space of the parameters.
> - $\mathcal{A}_j$ — the set of the training examples that unit $j$ can fit: it is active on them at initialization and their labels have the sign of its output weight.
> - $\mathcal{U}_k$ — the set of the training examples that are not fitted after $k$ jumps.
> - $\kappa_j$ — the exponent of unit $j$: near the limit the norm of the unit is $\alpha^{-\kappa_j}$ for an initialization scale $\alpha$, so that it starts at $\alpha$ and is of order one when $\kappa_j = 0$.
> - $G_{k,j}$ — the pull on unit $j$ after $k$ jumps, a vector in $\mathbb{R}^d$.
> - $\alpha$ — the scale of the initialization.

## Remarks

- The source writes `a_j` for the output weight, `S_j` for $\mathcal{A}_j$, `S_U` for the unfitted examples, `D_j` for the pull and `\ell_j` for the exponent.
- The exponents are not reset at a jump. A unit that has lost the race to one jump keeps its lead for the next one, and its pull is now smaller if the new unit has fitted some of its examples.
- After a jump, all examples in the set of the new unit have loss zero, and the new unit does not disturb the examples that were fitted before.
- The recursion ends with every example fitted exactly when each example is in the set of some unit.

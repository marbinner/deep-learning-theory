---
type: definition
kind: object
summary: "The problem an online optimizer solves: at each step a convex loss function is revealed after the point is chosen, and the optimizer is measured by its regret against the best fixed point."
source: "[[reddi2018convergence]]"
locator: "Section 2, Optimization setup"
review: draft
---

In **online convex optimization**, at each step $t$ the optimizer picks a point $\theta_t$ from a feasible set $\mathcal{F} \subseteq \mathbb{R}^p$, a convex loss function $\ell_t$ is then revealed, and the optimizer incurs the loss $\ell_t(\theta_t)$; the sequence of functions is unknown in advance and may be chosen adversarially. The optimizer is measured by its regret: the total loss it pays minus the total loss of the best fixed point of $\mathcal{F}$ in hindsight. A convex loss that is revealed one minibatch at a time is the loss of one step of this problem, and an optimizer whose average regret vanishes solves the underlying stochastic convex problem.

```quote
In this online setup, at each time step $t$, the optimization algorithm picks a point (i.e. the parameters of the model to be learned) $x_{t}\in\mathcal{F}$, where $\mathcal{F}\in\mathbb{R}^{d}$ is the feasible set of points. A loss function $f_{t}$ (to be interpreted as the loss of the model with the chosen parameters in the next minibatch) is then revealed, and the algorithm incurs loss $f_{t}(x_{t})$.
```

## Remarks

- The source writes the point `x_t` and the feasible set `\mathcal{F}`; the wiki writes $\theta_t$, the point of the parameter space, and keeps `\mathcal{F}` for the feasible set. The source writes the loss `f_t`; the wiki writes $\ell_t$, the loss of the wiki, with the step as its subscript.
- The functions are convex but not necessarily stochastic: the sequence can be arbitrary, which is what makes the counterexamples of [[reddi2018convergence]] possible. The stochastic convex problem of minimizing the expected loss over $\mathcal{F}$ is the special case in which the revealed function is the loss of one draw of the data.
- An optimizer with vanishing average regret on the online problem yields one for the stochastic problem, which is why the two settings are treated together in the convergence results of [[reddi2018convergence]].
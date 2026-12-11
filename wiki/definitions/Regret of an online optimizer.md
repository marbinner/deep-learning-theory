---
type: definition
kind: quantity
summary: The total loss an online optimizer pays over T steps minus the total loss of the best fixed point in hindsight; vanishing average regret means the optimizer converges to the optimum on average.
source: "[[reddi2018convergence]]"
locator: "Section 2, Optimization setup"
review: draft
---

For an [[Online convex optimization]] problem with loss functions $\ell_1, \dots, \ell_T$ revealed one step at a time and points $\theta_1, \dots, \theta_T$ chosen by the optimizer, the **regret** after $T$ steps is

$$\mathcal{R}_T = \sum_{1 \le t \le T} \ell_t(\theta_t) - \min_{\theta \in \mathcal{F}} \sum_{1 \le t \le T} \ell_t(\theta) ,$$

the loss the optimizer pays minus the loss of the best fixed point of the feasible set $\mathcal{F}$ in hindsight. The average regret $\mathcal{R}_T / T$ is what vanishes when the optimizer converges to the optimum on average: an algorithm whose average regret tends to zero is said to converge on the online problem.

```quote
The algorithm’s regret at the end of $T$ rounds of this process is given by $R_{T}=\sum_{i=1}^{T}f_{t}(x_{t})-\min_{x\in\mathcal{F}}\sum_{i=1}^{T}f_{t}(x)$.
```

> [!notation]
> - $T$ — the number of steps of the run.
> - $\mathcal{R}_T$ — the regret of an online optimizer after $T$ steps.

## Remarks

- The source writes the point `x_t` and the regret `R_T`; the wiki writes $\theta_t$ and $\mathcal{R}_T$, and writes the loss $\ell_t$ with the step as its subscript, as in [[Online convex optimization]].
- A non-zero average regret is the failure mode the counterexamples of [[reddi2018convergence]] exhibit: the iterates of Adam converge to a point whose regret per step stays away from zero, the worst in the feasible set for the constructed sequence.
- The regret compares against the best fixed point in hindsight, not against a moving optimum; it is therefore a worst-case-over-sequences measure, and a bound on it is a guarantee for every sequence of convex losses, adversarial or not.
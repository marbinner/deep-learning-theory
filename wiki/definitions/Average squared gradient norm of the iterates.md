---
type: definition
kind: quantity
summary: The average of the squared gradient norm over the first T iterates of an optimizer, the quantity a convergence result for a non-convex objective bounds.
source: "[[li2023convergence]]"
locator: "Theorem 4.1"
review: draft
---

For an optimizer that produces iterates $\theta_1, \dots, \theta_T$ on an objective $\mathcal{L}$, the **average squared gradient norm of the iterates** is

$$\frac{1}{T} \sum_{1 \le t \le T} \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert^2 ,$$

the mean of the squared [[Gradient norm of the iterates|gradient norm]] along the run. It is the quantity that convergence results for non-convex objectives bound: a bound that falls to zero says the iterates visit [[Critical point|critical points]] on average, though it says nothing about which point the iterates converge to, and nothing about the loss they reach.

```quote
Then with probability at least $1-\delta$, we have $\left\|\nabla f(x_{t})\right\|\leq G$ for every $1\leq t\leq T$, and $\frac{1}{T}\sum_{t=1}^{T}\left\|\nabla f(x_{t})\right\|^{2}\leq\epsilon^{2}$.
```

> [!notation]
> - $T$ — the number of steps of the run.

## Remarks

- The source writes the objective `f`, the iterates `x_t` and the gradient `\nabla f(x_t)`; the wiki writes $\mathcal{L}$ and $\theta_t$, as in [[Gradient norm of the iterates]].
- A small average does not make every iterate small: the bound can be carried by a few steps and the rest of the run can stay away from critical points. The same source also bounds the gradient norm at every single step by a constant, which is a different claim.
- The average is over the path of the optimizer, so it depends on the algorithm and on its hyperparameters; it is not a property of the objective alone.
---
type: assumption
aliases: [Bounded-norm inputs, Inputs of norm at most rho]
summary: Every input has Euclidean norm at most a bound $\varrho$; nothing is assumed about how the inputs are distributed in the ball.
axis: data
source: "[[neyshabur2018pacbayes]]"
locator: "Section 1.1"
review: draft
---

Every input has Euclidean norm at most $\varrho$: the input space is $\mathcal{X} = \{x \in \mathbb{R}^{n} : \lVert x \rVert \le \varrho\}$, for a bound $\varrho > 0$. Nothing is assumed about how the inputs are distributed in it.

```quote
Consider the classification task with input domain $\mathcal{X}_{B,n}=\left\{\mathbf{x}\in\mathbb{R}^{n}\mid|\sum_{i=1}^{n}x_{i}^{2}\leq B^{2}\right\}$ and output domain $\mathbb{R}^{k}$ where the output of the model is a score for each class and the class with the maximum score will be selected as the predicted label.
```

> [!notation]
> - $\varrho$ — the radius of the Euclidean ball that contains the inputs: every input has norm at most $\varrho$. The source writes `$B$` for it.

## Remarks

[[Inputs in the unit ball]] is the case $\varrho = 1$. A bound that holds under this assumption holds for every distribution supported on the ball, and its constants may depend on $\varrho$.

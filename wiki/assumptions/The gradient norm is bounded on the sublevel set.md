---
type: assumption
summary: The gradient of the objective has a finite largest norm on the sublevel set of the initialization, so that the local smoothness has a finite bound there.
axis: objective
source: "[[zhang2020why]]"
locator: "Assumption 4"
review: draft
---

For an initialization $\theta_0$, the gradient of the training objective is bounded on the set of parameters whose value is no larger than at the initialization: the quantity

$$M := \sup \bigl\{ \lVert \nabla_\theta \mathcal{L}(\theta) \rVert : \mathcal{L}(\theta) \le \mathcal{L}(\theta_0) \bigr\}$$

is finite.

```quote
#### Assumption 4 .

Given an initialization $x_{0}$, we assume that

$$M:=\sup\{\|\nabla f(x)\|\ |\ x\ \text{such that}\ f(x)\leq f(x_{0})\}<\infty.$$

This assumption is in fact necessary, as our next theorem reveals.
```

> [!notation]
> - $M$ — the largest gradient norm on the sublevel set of the initialization.

## Remarks

- The source writes the parameters as `x` and the objective as `f`; this note writes $\theta$ and $\mathcal{L}$, as the [[Notation]] does, and keeps the source's letter `M` for the bound.
- The condition is what makes the [[Curvature growing at most linearly with the gradient norm]] condition give a finite smoothness constant $L_0 + L_1 M$ along the run: the source says that it is necessary, as its lower bound for gradient descent with a fixed step size reveals (Assumption 4 and Theorem 4). Theorem 6 is the matching upper bound, whose step bound contains $M$ through the factor $ML_1 + L_0$.
- The sublevel set is the one of the initialization, so the constant depends on where the run starts; the source quantifies its bounds over functions and initializations for which the constant is finite.

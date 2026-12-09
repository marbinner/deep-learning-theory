---
type: assumption
aliases: [Learning rate below the stability threshold]
summary: The learning rate of gradient descent is constant and small enough that one step of the descent lemma lowers the objective.
axis: algorithm
implies: ["[[Small constant learning rate]]"]
source: "[[rotaru2024exact]]"
locator: "Section 1.1"
review: draft
---

The learning rate $\eta$ of [[Gradient descent (definition)|gradient descent]] is the same at every step and lies below two over the upper curvature bound $U$ of [[Lipschitz gradient of the training objective]]:

$$0 < \eta U < 2 .$$

```quote
Starting from some initial point $x_{0}\in\mathbb{R}^{d}$, we consider $N$ iterations of gradient descent with fixed stepsizes $\gamma_{i}\in(0,\tfrac{2}{L})$, defined as:

$\displaystyle x_{i+1}=x_{i}-\gamma_{i}\nabla f(x_{i}),\quad\forall i=0,\dots,N-1.$ (GD)

The constraint on the stepsize values ensures a decrease in the function value after a single iteration.
```

> [!notation]
> - $U$ — the upper bound on the curvature of the objective: the constant of the Lipschitz gradient, equal to the largest magnitude of an eigenvalue of its Hessian.

## Remarks

- The source writes the step size `γ` and the objective `f`; the wiki writes $\eta$ and $\mathcal{L}$. The source writes the upper curvature bound `L`; the wiki writes $U$, since $L$ is the depth of a network in this wiki.
- The bound is the stability condition of [[ahn2022understanding]] read the other way round: $U < 2/\eta$ is the same inequality. The source says that the constraint is what makes one step lower the objective, and [[ahn2022understanding]] call the range it defines the stable regime.
- A step size at or above the threshold is not excluded from training; it is what the [[Edge of stability]] is about, and [[rotaru2024exact]] treat it with a step size sequence that is not constant (Theorem 2.18). This condition is the range in which the constant step size has a bound at all.
- The condition is about the algorithm and the objective together, since the bound it gives depends on $U$; a result that needs only that the step size is constant and small states its own bound under [[Small constant learning rate]] instead.
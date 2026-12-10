---
type: result
summary: Approximating a gradient by a finite difference takes one evaluation of the function per parameter, and two per parameter for a central difference, so its cost grows with the number of parameters.
rigor: proved
kind: proposition
provenance: published
source: "[[baydin2018automatic]]"
locator: "Section 2.1"
about: ["[[Backpropagation]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
review: draft
---

A finite difference replaces the derivative of the objective with respect to one parameter by the difference of two values of the objective divided by a small step, and the gradient in $p$ parameters therefore needs one evaluation of the objective for each of them, $p + 1$ in all; the central difference needs $2p$ evaluations. The cost of the gradient grows in proportion to the number of parameters, and the step has to be chosen with care, because a smaller step lowers the truncation error and raises the round-off error at the same time.

```quote
where $\mathbf{e}_{i}$ is the $i$-th unit vector and $h>0$ is a small step size. This has the advantage of being uncomplicated to implement, but the disadvantages of performing $O(n)$ evaluations of $f$ for a gradient in $n$ dimensions and requiring careful consideration in selecting the step size $h$.
```

## Proof

The source states the count in Section 2.1, and Section 2.1 also states the trade-off of the step: truncation error tends to zero as the step tends to zero, while round-off error grows as the step falls, so the two errors pull in opposite directions and the approximation is ill-conditioned. The count is that of the formula: one evaluation of the objective for each parameter for the one-sided difference, and two for the central difference, which the source gives as $2mn$ evaluations for the Jacobian of a function from $\mathbb{R}^{n}$ to $\mathbb{R}^{m}$; a scalar objective is the case with one output.

## Remarks

- The comparison with the reverse mode is the point: [[Reverse-mode differentiation computes a gradient at a constant multiple of the cost of the function]] computes the same $p$ derivatives in a number of operations that does not multiply by $p$, because it reads the local derivatives instead of evaluating the objective again.
- The source reports that the $O(n)$ complexity of the finite difference for a gradient in $n$ dimensions is the main obstacle to its use in machine learning, where that number can be millions or billions (Section 2.1).
- A finite difference returns an approximation, where the chain rule returns the derivative itself; the gap is the truncation error, and the step size sets it.

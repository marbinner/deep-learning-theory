---
type: assumption
summary: The activation is analytic on the real line and is not a polynomial function.
axis: architecture
source: "[[du2019gradient]]"
locator: "Condition 3.2"
review: draft
---

The activation $\varphi$ is analytic on $\mathbb{R}$ and is not a polynomial: no polynomial agrees with it on an interval. Softplus satisfies it.

```quote
$\sigma\left(\cdot\right)$ is analytic and is not a polynomial function. [...] This assumption is used to guarantee the positive-definiteness of certain Gram matrices which we will define later. Softplus function satisfies this assumption by definition.
```

## Remarks

- The condition is used for the strict positive definiteness of the recursive kernel, not for the convergence rate itself: it enters through [[The recursive kernel of a width-normalized network is positive definite when no two inputs are parallel]].
- It is stronger than [[Non-polynomial activation]] and than [[Smooth non-polynomial activation]], which asks for infinite differentiability rather than analyticity.
- The source writes the activation as `\sigma`; here it is $\varphi$.

---
type: assumption
summary: The scalar prediction of the network is twice continuously differentiable in its parameters, for every input.
axis: architecture
source: "[[izmailov2018averaging]]"
locator: "Section 3.5"
review: draft
---

For every input $x$, the prediction $f(x; \theta)$ of the network is a scalar that is twice continuously differentiable as a function of the parameter vector $\theta$, so that a Taylor expansion in the parameters has a remainder of second order in the size of the step.

```quote
Let $f(\cdot)$ denote the predictions of a neural network parametrized by weights $w$. We will assume that $f$ is a scalar (e.g., the probability for a particular class) twice continuously differentiable function with respect to $w$.
```

## Remarks

- The assumption is about the smoothness of the network in its parameters, not in its inputs, and it holds for every fixed input separately.
- It is what makes the difference between averaging weights and averaging predictions second order in the spread of the parameters, as [[Averaging the weights of nearby networks approximates averaging their predictions]] states.
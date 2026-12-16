---
type: assumption
summary: "The activation is smooth, analytic and not a polynomial, and its derivatives up to the third order are bounded and Lipschitz, as the convergence proof of implicit gradient descent requires."
axis: architecture
source: "[[xu2024convergence]]"
locator: "Assumption 2.1"
review: draft
---

The activation function $\varphi$ is smooth and analytic and is not a polynomial function, and its derivatives up to the third order are bounded and Lipschitz: there is a constant that bounds the third derivative, and the derivatives of orders zero to three are Lipschitz.

```quote
There exists a constant $c>0$ such that [...] where $k\in\{0,1,2,3\}$. Moreover, $\sigma(\cdot)$ is analytic and is not a polynomial function.
```

## Remarks

- Analyticity and "not a polynomial" rule out polynomials of any degree; the source's Remark 2.1 lists softplus, logistic and hyperbolic tangent among the activations that satisfy the assumption.
- The derivatives are bounded and Lipschitz: the convergence proof estimates the change of the gradients along the training path through them.
- The assumption also asks that the $n$-th derivative of the activation, for every integer $n \ge 2$, decay at infinity like a function that tends to zero, with $x$ times the function at $b x$ over the function at $x$ tending to zero for every $b > 1$; this note states the boundedness and Lipschitz part that the convergence estimate uses.
- The source writes the activation $\sigma$; the wiki writes it $\varphi$, its global symbol for the activation function, and this note and the statements that use it follow the wiki.
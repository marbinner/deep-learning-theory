---
type: assumption
summary: "The activation is smooth and its derivatives up to the fourth order are bounded by a constant."
axis: architecture
source: "[[wang2022when]]"
locator: "Theorem 4.4"
review: draft
---

The activation function of the physics-informed neural network is smooth and there is a constant $C$ that bounds the absolute value of each of its derivatives up to the fourth order, so that

$$\left| \varphi^{(k)} \right| \le C \quad \text{for } k = 0, 1, 2, 3, 4.$$

```quote
the activation has to be $4$-th order smooth and all its derivatives are bounded. The last assumption is not a strong restriction since it is satisfied by most of the activation functions commonly used for PINNs such as sigmoids, hyperbolic tangents, sine functions, etc. [...] (iii) the activation function $\sigma$ is smooth and $|\sigma^{(k)}|\leq C$ for $k=0,1,2,3,4$, where $\sigma^{(k)}$ denotes $k$-th order derivative of $\sigma$.
```

> [!notation]
> - $C$ — a constant that bounds the derivatives of the activation, and, in [[Bounded parameters, residuals and integrals along the training path of a physics-informed neural network]], the parameters and the integrals along the training path; the same letter in each, as in the source.

## Remarks

- The source states this as condition (iii) of its Theorem 4.4 and says it is not a strong restriction: sigmoids, hyperbolic tangents and sine functions satisfy it (Section 4).
- The fourth derivative is what the second derivative of the residual needs twice: the residual of the one-dimensional Poisson equation carries $\ddot{u}$ (its Equation 4.3), and the proof bounds the change of $\ddot{u}$ along the training path with the third and fourth derivatives.
- The condition says nothing about the size of the derivatives beyond boundedness, and it rules out activations whose higher derivatives grow, such as polynomials.
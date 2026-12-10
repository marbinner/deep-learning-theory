---
type: assumption
summary: The activation of the network is infinitely differentiable and is not a polynomial.
axis: architecture
source: "[[poggio2017why]]"
locator: "Section 3.3"
review: draft
---

The activation $\varphi$ of the network is infinitely differentiable on the real line and is not a polynomial. The statement that uses the assumption fixes the network whose units carry this activation.

```quote
Let $\sigma:\R\to\R$ be infinitely differentiable, and not a polynomial. [...] In [27, Theorem 2.1], the theorem is stated under the condition that $\sigma$ is infinitely differentiable, and there exists $b\in\R$ such that $\sigma^{(k)}(b)\not=0$ for any integer $k\geq 0$. It is proved in [28] that the second condition is equivalent to $\sigma$ not being a polynomial.
```

## Remarks

- The source writes the activation as `\sigma`; here it is $\varphi$, the wiki's symbol for the activation.
- The condition is not met by the ReLU, which is not differentiable at the origin; the source says that the results for this class are expected to hold for the ReLU after smoothing it in an arbitrarily small interval around the origin (Section 3.4).
- The source states the condition for a shallow network with this activation; the smoothness of the activation is what makes the polynomials of many variables lie in the closure of the span of the units.

---
type: assumption
summary: The parameters are independent centred Gaussian with one variance, and that variance equals a negative power of the width as the width goes to infinity.
axis: [initialization, regime]
source: "[[jacot2022saddle]]"
locator: "Section 3"
review: draft
---

Every parameter of the network is an independent centred Gaussian random variable with a common variance, and that variance equals $w^{-\gamma}$ for an exponent $\gamma \ge 1 - 1/L$, where $w$ is the width of the hidden layers and $L$ the depth. The width goes to infinity.

```quote
Suppose that the set of matrices that minimize $C$ is non-empty, has Lebesgue measure zero, and does not contain the zero matrix. Let $\theta$ be i.i.d. centered Gaussian r.v. of variance $\sigma^{2}=w^{-\gamma}$ where $1-\frac{1}{L}\leq\gamma<\infty$.
```

> [!notation]
> - $\gamma$ — the exponent of the scaling of the initialization variance with the width.

## Remarks

- The condition joins the initialization and the regime because it is a relation between the two: the variance is a property of the initialization, and the power of the width at which it is taken is a statement about which size is large.
- The lower bound on $\gamma$ is what keeps the variance of the matrix computed by the network from exploding as the width grows ([[jacot2022saddle]], Section 3).
- Three values of the exponent mark three regimes: $\gamma = 1 - 1/L$ is the neural tangent kernel parametrization, $\gamma = 1$ the mean-field or maximal update parametrization, and $\gamma > 1$ the regime in which the initialization sits near a saddle ([[jacot2022saddle]], Section 3).

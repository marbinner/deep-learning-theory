---
type: result
summary: The vector field obtained by aggregating conditional vector fields that generate conditional probability paths generates, through the continuity equation, the marginal probability path obtained by mixing those paths over the data sample.
rigor: proved
kind: theorem
provenance: published
source: "[[lipman2022flow]]"
locator: "Theorem 1"
about: ["[[Flow matching]]"]
assumes: ["[[Positive marginal density along the probability path]]"]
independent-of: [data, target, initialization, algorithm, regime]
uses: ["[[Normalizing flows]]"]
review: draft
---

Let $q$ be the distribution of the data sample $x_1$, and let $p_t(x \mid x_1)$ be a conditional probability path, with $p_0(x \mid x_1)$ a simple distribution and $p_1(x \mid x_1)$ concentrated around $x_1$. Suppose each conditional vector field $u_t(x \mid x_1)$ generates its conditional path, and the marginal density is positive at every point and time, so that the marginal vector field is defined by the aggregation of the source:

$$u_t(x) = \int u_t(x \mid x_1) \frac{p_t(x \mid x_1) q(x_1)}{p_t(x)} \,\mathrm{d}x_1.$$

Let $p_t$ be the marginal probability path, the mixture of the conditional paths over $q$:

$$p_t(x) = \int p_t(x \mid x_1) q(x_1) \,\mathrm{d}x_1.$$

Then $u_t$ generates $p_t$: the pair $(u_t, p_t)$ satisfies the continuity equation

$$\partial_t p_t(x) + \nabla \cdot \big( p_t(x) u_t(x) \big) = 0.$$

A flow trained to regress $u_t$ therefore carries the simple distribution at time $0$ to (approximately) the data distribution at time $1$, without any simulation of the flow during training.

```quote
Given vector fields $u_{t}(x|x_{1})$ that generate conditional probability paths $p_{t}(x|x_{1})$, for any distribution $q(x_{1})$, the marginal vector field $u_{t}$ in equation 8 generates the marginal probability path $p_{t}$ in equation 6, i.e., $u_{t}$ and $p_{t}$ satisfy the continuity equation (equation 26).
```

> [!notation]
> - $u$ — the vector field of a flow, as a function of time and of the point; $u_t(x \mid x_1)$ is a conditional vector field.
> - $q$ — the distribution that the conditional paths are mixed over: the data sample $x_1$, or, with a pair of endpoints, the coupling of the source and target points.
> - $z$ — the conditioning variable of conditional flow matching: the pair of a source point and a target point, drawn jointly from the coupling.

## Proof

The source proves it in Appendix A: substituting the two definitions into the continuity equation, the integral over $x_1$ of the time derivative of $p_t(x \mid x_1) q(x_1)$ equals the integral of the divergence of $u_t(x \mid x_1) p_t(x \mid x_1) q(x_1)$, because each conditional pair satisfies its own continuity equation; the source notes that Theorem 1 also follows from the Diffusion Mixture Representation Theorem of Peluchetti (2021).

## Remarks

- The theorem says nothing about what the learned field does away from the support of the marginal path, and nothing about the error of a trained model: it is a statement about the target field, not about the regression that estimates it.
- Tong et al. state the same result for a general conditioning variable and its coupling, as their Theorem 3.1, which they say holds under some mild conditions and under minor conditions on $q(z)$ that the text does not state; with the conditional path of a single data sample it is the theorem above.
- The aggregation assumes the marginal density positive; [[Positive marginal density along the probability path]] is that condition, and [[The conditional flow matching loss has the same gradients as the flow matching loss]] is what it buys.
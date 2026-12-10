---
type: assumption
summary: The density of the marginal probability path is positive at every point and every time, so that the conditional vector fields aggregate into the marginal vector field.
axis: objective
source: "[[lipman2022flow]]"
locator: "Section 3.1, Eq. (8)"
review: draft
---

Let $p_t$ be the marginal probability path that flow matching targets, with density $p_t(x)$ at time $t$. Suppose $p_t(x) > 0$ for every $x$ in the state space and every $t \in [0,1]$. Then the marginal vector field is defined by the aggregation in Eq. (8) of the source,

$$u_t(x) = \int u_t(x \mid x_1) \frac{p_t(x \mid x_1) q(x_1)}{p_t(x)} \,\mathrm{d}x_1,$$

where $u_t(x \mid x_1)$ generates the conditional path $p_t(x \mid x_1)$ and $q$ is the distribution of the data sample $x_1$, and the gradient equivalence of the conditional and the marginal objective holds.

```quote
Interestingly, we can also define a marginal vector field, by “marginalizing” over the conditional vector fields in the following sense (we assume $p_{t}(x)>0$ for all $t$ and $x$): [...] $$u_{t}(x)=\int u_{t}(x|x_{1})\frac{p_{t}(x|x_{1})q(x_{1})}{p_{t}(x)}dx_{1},$$
```

> [!notation]
> - $u$ — the vector field of a flow, as a function of time and of the point; $u_t(x \mid x_1)$ is a conditional vector field.
> - $q$ — the distribution that the conditional paths are mixed over: the data sample $x_1$, or, with a pair of endpoints, the coupling of the source and target points.

## Remarks

- The source writes the condition where it defines the marginal vector field, next to Eq. (8), and again as the hypothesis of Theorem 2. Tong et al. state it as the hypothesis of their Theorem 3.2.
- The assumption rules out a marginal path that vanishes on an open set at some time; it does not say that a Gaussian conditional path keeps the marginal density positive, which the sources do not prove.
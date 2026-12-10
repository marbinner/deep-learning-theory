---
type: definition
kind: quantity
summary: The squared fraction of a first-layer weight that lies in the target's index subspace.
source: "[[dandi2023how]]"
locator: "Section 3.3, equations (14) and (17)"
models: ["[[Multi-index models]]"]
review: draft
---

Let $w_i$ be the first-layer weight vector of unit $i$ of a two-layer network, and let $\mathcal{U}$ be the index subspace of the target, the span of its relevant directions. The **captured fraction** of the weight is

$$\frac{\lVert \varpi_i \rVert^2}{\lVert w_i \rVert^2}, \qquad \varpi_i = P_{\mathcal{U}} w_i,$$

the squared fraction of the weight that lies in the target's subspace, where $\varpi_i$ is the projection of $w_i$ onto that subspace. It lies between zero and one, and it is the quantity that says how far the weights of a trained network have moved towards the target: a fraction that vanishes means that the weight is, in the limit, orthogonal to every relevant direction.

```quote
Hence, a crucial object in our analysis is given by the projection of the network weights in the space spanned by the target relevant directions: [...] where $\Pi^{\star}$ is the orthogonal projection on $V^{\star}$.
```

> [!notation]
> - $\mathcal{U}$ — the index subspace of the target, the span of its index directions.
> - $\varpi_i$ — the projection of the first-layer weight of unit $i$ onto the target's index subspace.
> - $P_{\mathcal{U}}$ — the orthogonal projection onto the index subspace.

## Remarks

- The quantity is a property of one unit, not of the network: a run in which every unit has a vanishing captured fraction has learned nothing, and one in which every unit keeps a positive fraction has a [[Non-vanishing captured fraction|non-vanishing captured fraction]].
- The source introduces it through the projection of the weights onto the target subspace and then bounds the ratio from below and from above in its Theorems 5 and 4 (Section 3.3).
- The source writes the projection as `\pi_i^1` and the index subspace as `V^{\star}`; this note writes $\varpi_i$ and $\mathcal{U}$, because `\pi` is the circle ratio in this wiki's notation and `V` the variance term of a risk.

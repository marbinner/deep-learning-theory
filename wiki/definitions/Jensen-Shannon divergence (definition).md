---
type: definition
kind: quantity
summary: A symmetric divergence between two probability distributions, the average of the two Kullback–Leibler divergences from the distributions to their mixture.
source: "[[goodfellow2014generative]]"
locator: "Eqs. (5) and (6)"
review: draft
---

For two probability distributions $Q$ and $Q'$ on a space, the **Jensen–Shannon divergence** is

$$\operatorname{JS}(Q \Vert Q') = \frac{1}{2}\operatorname{KL}\left(Q \Vert \frac{Q + Q'}{2}\right) + \frac{1}{2}\operatorname{KL}\left(Q' \Vert \frac{Q + Q'}{2}\right),$$

where $(Q + Q')/2$ is the mixture that puts half its mass on each of the two distributions. It is symmetric, non-negative, and zero exactly when $Q = Q'$.

> [!notation]
> - $\operatorname{JS}$ — the Jensen–Shannon divergence of one distribution from another.
> - $Q$ — a probability distribution; $Q'$ is a second one of the same kind.

```quote
and that by subtracting this expression from $C(G)=V(D_{G}^{*},G)$, we obtain:

$$C(G)=-\log(4)+KL\left(p_{\text{data}}\left\|\frac{p_{\text{data}}+p_{g}}{2}\right.\right)+KL\left(p_{g}\left\|\frac{p_{\text{data}}+p_{g}}{2}\right.\right)$$

where KL is the Kullback–Leibler divergence. We recognize in the previous expression the Jensen–Shannon divergence between the model’s distribution and the data generating process:

$$C(G)=-\log(4)+2\cdot JSD\left(p_{\text{data}}\left\|p_{g}\right.\right)$$
```

## Remarks

- The source writes the data density as `p_data` and the generator's as `p_g`, and its `JSD` is the divergence above: its Eq. (5) writes the value as minus log four plus the sum of the two Kullback–Leibler divergences to the average distribution, and Eq. (6) writes that sum as twice the divergence, which is the definition here.
- The divergence is the quantity that the value of the [[Generative adversarial game (definition)|generative adversarial game]] is, up to an additive constant, when the discriminator is optimal for the generator: this is what [[The generative adversarial game has its only optimum where the generator reproduces the data]] states.
- It is a divergence and not a distance: it is symmetric here but it does not satisfy the triangle inequality.

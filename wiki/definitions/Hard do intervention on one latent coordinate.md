---
type: definition
kind: object
summary: A do intervention sets one coordinate of the latent variable to a fixed value and draws the remaining coordinates from an interventional distribution.
axis: data
source: "[[ahuja2023interventional]]"
locator: "Section 5.1, Eq. (4)"
review: draft
---

A **hard do intervention on coordinate $i$** of the latent variable $z \in \mathbb{R}^r$ fixes $z_i$ to a constant value $z^\star$ and draws the remaining coordinates $z_{-i}$ from a distribution $\mathbb{P}^{(i)}_{-i}$, so that the latent distribution under the intervention is

$$z_i = z^\star, \qquad z_{-i} \sim \mathbb{P}^{(i)}_{-i}.$$

```quote
Suppose $z$ is generated from a structural causal model with an underlying DAG (Pearl, 2009). Formally, a $do$ intervention on one latent dimension fixes it to some constant value. The distribution of the children of the intervened component is affected by the intervention, while the distribution of remaining latents remains unaltered. Based on this property of $do$ intervention, we characterize the distribution $\mathbb{P}_{Z}^{(i)}$ in Eq. 2 as $\displaystyle z_{i}=z^{*};\qquad z_{-i}\sim\mathbb{P}_{Z_{-i}}^{(i)},$ (4) where $z_{i}$ takes a fixed value $z^{*}$. The remaining variables in $z$, $z_{-i}$, are sampled from $\mathbb{P}_{Z_{-i}}^{(i)}$.
```

> [!notation]
> - $z$ — the latent variable, a vector in $\mathbb{R}^r$.
> - $r$ — the number of dimensions of the latent variable.

## Remarks

The definition is the source's Eq. (4). The source notes that $\mathbb{P}^{(i)}_{-i}$ covers interventions in causal directed acyclic graphs, interventions in cyclic graphical models, and sampling the remaining coordinates from their observational conditional at the fixed value. It is a condition on the `data` because it specifies how the interventional latent distribution is generated.

The source writes the interventional latent distribution as `P^{(i)}_{Z}` and the fixed value as `z^{*}`; this note writes them $\mathbb{P}^{(i)}_z$ and $z^\star$.

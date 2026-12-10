---
type: definition
kind: property
summary: A class of flows has this property for a class of densities when every density in the class is the density of some flow in it, with any base density it allows.
source: "[[papamakarios2021normalizing]]"
locator: "Section 2.2"
review: draft
---

A class of [[Normalizing flow|flows]] has the **universal density approximation property** for a class $\mathcal{Q}$ of densities if, for every density $q \in \mathcal{Q}$ and every base density $\rho$ that the class allows, the class contains a transformation $T$ such that

$$q(x) = \frac{\rho(T^{-1}(x))}{\lvert \det J(T^{-1}(x)) \rvert} \qquad \text{for every } x \in \mathbb{R}^d .$$

In words, every density in the class is the density of some flow in the class: the transformation is allowed to depend on the target, and no approximation error is allowed. The property is about exact representation, not about the closure of the class, and it is not relative to a norm or a compact set. The source calls a class with the property a universal approximator, and proves the property for the class of flows when the densities are positive everywhere and have differentiable conditional distributions.

> [!notation]
> - $\mathcal{Q}$ — the class of densities on $\mathbb{R}^d$ for which the property is claimed.

```quote
Before discussing the particulars of flows, a question of foremost importance is: how expressive are flow-based models? Can they represent any distribution ${p}_{\mathrm{x}}({\mathbf{x}})$, even if the base distribution is restricted to be simple? We show that this universal representation is possible under reasonable conditions on ${p}_{\mathrm{x}}({\mathbf{x}})$.
```

## Remarks

- The source writes the target density as `p_x` and the base density as `p_u`; this note writes them $q$ and $\rho$, the symbols of the definition of a normalizing flow.
- The property is about a class: a single flow has one density, and universality is the claim that a family of transformations is rich enough to reach every density in $\mathcal{Q}$.
- A flow class that has the property can still fail to reach a target outside $\mathcal{Q}$. The positivity condition of the class is a restriction and not a technicality: a density that vanishes on an open set is not the density of a flow whose base density is positive everywhere, which [[The density of a flow is positive on the same connected components as its base density|the page on normalizing flows states as a separate result]].
---
type: definition
kind: object
summary: The set of parameters that a group of symmetries carries one given parameter vector to; a continuous group makes it a flat direction of the loss through a minimum.
source: "[[zhao2023symmetries]]"
locator: "Proposition 3.2"
about: ["[[Symmetries of the loss landscape]]"]
review: draft
---

Let $G$ act on the parameter space $\mathbf{Param}$, so that every $\vartheta \in G$ moves every $\theta \in \mathbf{Param}$ to a parameter $\vartheta \cdot \theta$ that the axioms of the group action decide, and let $\mathcal{L}$ be a loss invariant under the action, as in [[Rescaling symmetry]]. The **orbit** of $\theta$ under $G$ is the set that $G$ carries $\theta$ to:

$$\mathrm{Orb}(\theta) = \{\, \vartheta \cdot \theta : \vartheta \in G \,\}.$$

The orbit of a critical point of $\mathcal{L}$ is a set of critical points, and the orbit of a local minimum is a set of local minima ([[zhao2023symmetries]], Proposition 3.2).

```quote
If $\theta^{*}$ is a critical point (resp. local minimum) of $\mathcal{L}$, then so is $g\cdot\theta^{*}$ for any $g\in G$. [...] This set is known as the orbit of $\theta^{*}$ under the action of $G$. The orbits of different parameter values may be of different dimensions. However, in many cases, there is a “generic” or most common dimension, which is the orbit dimension of any randomly chosen $\theta$.
```

> [!notation]
> - $\mathbf{Param}$ — the parameter space of the network, the set of its parameters.
> - $\vartheta$ — an element of the group $G$; it acts on the parameters, and $\vartheta \cdot \theta$ is the parameter it moves $\theta$ to.
> - $G$ — a group of invertible transformations of the parameter space; its elements act on the parameters.
> - $M$ — an element of the Lie algebra of $G$: the directions $M \cdot \theta$ tangent to the orbit at $\theta$.
> - $\mathrm{Orb}(\theta)$ — the orbit of $\theta$: the set of parameters that the symmetry group carries $\theta$ to.

## Remarks

- When $G$ is a continuous group and $\theta$ is a local minimum, the orbit through $\theta$ is a connected set of minima of one and the same loss value, which is what [[Symmetries of the loss landscape]] calls a flat direction: the tangent space to the orbit at $\theta$ is made of the directions $M \cdot \theta$ of the infinitesimal action, and the gradient of the loss is orthogonal to all of them ([[zhao2023symmetries]], Proposition 3.4).
- The source tabulates the dimension of a generic orbit for the symmetries of a two-layer network ([[zhao2023symmetries]], Theorem 3.3): it is the dimension of the group when the hidden width is at most the larger of the input and output widths, and smaller than it otherwise.
- A finite group, such as the permutation group of the hidden units, has orbits of several points rather than a continuum: the minima it carries one minimum to are isolated from each other, and the loss has no flat direction along it ([[zhao2023symmetries]], Section 3.3).
- The source also uses the word orbit for the set of minima that the group reaches from one minimum; the definition here is the same set, seen from the parameter that the group moves.
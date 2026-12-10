---
type: definition
kind: object
axis: architecture
summary: A network is equivariant to a group when transforming its input transforms the activation of every layer by the same action.
source: "[[kondor2018generalization]]"
locator: "Definition 3"
review: draft
---

Let $G$ be a group that acts on the index set of every layer of a feed-forward network, and let $T_g$ be the action that it induces on feature maps, $(T_g\Phi)(z) = \Phi(g^{-1}z)$ at a point $z$ of the index set. The network is **$G$-equivariant** if replacing its input by $T_g\Phi$, for any $g \in G$, replaces the activation of every layer by $T_g$ applied to that activation; the input counts as layer $0$.

```quote
Let $\mathcal{N}$ be a feed-forward neural network as defined in Definition 1, and $G$ be a group that acts on each index space $\mathcal{X}_{0},\ldots,\mathcal{X}_{L}$. Let $\mathbb{T}^{0},\mathbb{T}^{1},\ldots,\mathbb{T}^{L}$ be the corresponding actions on $L_{V_{0}}(\mathcal{X}_{0}),\ldots,L_{V_{L}}(\mathcal{X}_{L})$. We say that $\mathcal{N}$ is a $G$–equivariant feed-forward network if, when the inputs are transformed $f_{0}\mapsto\mathbb{T}^{0}_{g}(f_{0})$ (for any $g\in G$), the activations of the other layers correspondingly transform as $f_{\ell}\mapsto\mathbb{T}^{\ell}_{g}(f_{\ell})$.
```

> [!notation]
> - $G$ — the group whose action is respected.
> - $g$ — an element of the group $G$.
> - $T_g$ — the action of the group element on feature maps: it moves the value at one point of the index set to another.
> - $\Phi$ — a feature map: the activation of a layer, as a function on the index set of that layer.
> - $z$ — a point of the index set of a layer, at which a feature map is evaluated.

## Remarks

- Invariance is the special case in which the action on the output layer is the identity, so that the output does not change at all; [[kondor2018generalization]] notes that an equivariant network becomes an invariant one by appending a layer that averages over the group.
- The definition is about the activations of every layer, not only about the function the network computes: a network is equivariant when the transformation of its input carries through each layer, so a network that computes the same function by another route need not be equivariant in this sense.
- A network may be equivariant to a subgroup of the symmetries of its input and to no larger group: subsampling on a subgroup does exactly this in [[cohen2016group]], while pooling over the cosets of a subgroup instead keeps equivariance to the whole group.
- The source allows the index sets to be finite or continuous. An implementation has finitely many of them, and the definition is used here in that case.

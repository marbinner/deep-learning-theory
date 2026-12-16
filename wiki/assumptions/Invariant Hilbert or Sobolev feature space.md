---
type: assumption
summary: "The hypothesis class is a Hilbert feature space closed under the group action, on which the action is unitary, and the class is finite-dimensional or Sobolev."
axis: architecture
source: "[[soleymani2026efficient]]"
locator: "Section 3 and Section 4.1"
review: draft
---

The hypothesis class is a Hilbert feature space $\mathcal{H}\subseteq L^2(\mathcal{M})$ closed under the action of the compact group $G$, and the action is isometric (unitary) on $\mathcal{H}$. In the finite-dimensional regime, $\mathcal{H}$ is a finite-dimensional Hilbert feature space whose kernel or feature map can be evaluated; in the Sobolev regime, $\mathcal{H}=\mathcal{H}^s(\mathcal{M})$ for an order $s>d/2$, truncated to the expressed number of eigenfunctions (see [[Sobolev smoothness above half the dimension]]).

```quote
Throughout the paper, we work with a Hilbert feature space
$\mathcal{H}\subseteq L^{2}(\mathcal{M})$ that is closed under the group action, and
we assume that this action is isometric (unitary) on $\mathcal{H}$. This is a natural
compatibility condition between the feature space and the transformations: in
finite dimensions, it can be enforced by choosing an invariant inner product,
while in geometric settings it is canonically satisfied by many spectral
constructions. In particular, on manifold domains, Laplace–Beltrami eigenspaces
and their finite-dimensional truncations provide natural feature spaces that are
compatible with both the geometry of $\mathcal{M}$ and Sobolev regularity. For
example, when $\mathcal{M}$ is the sphere, these eigenspaces are the spaces of
spherical harmonics. We denote by $\mathcal{H}^{G}$ the subspace of $G$-invariant functions in $\mathcal{H}$.
```

> [!notation]
> - $\mathcal{M}$ — the input manifold.
> - $G$ — the compact group acting on $\mathcal{M}$ and on $\mathcal{H}$.
> - $s$ — the Sobolev smoothness order.

## Remarks

- The source says the unitary condition can be enforced in finite dimensions by choosing an invariant inner product and is canonically satisfied on manifold domains by Laplace–Beltrami eigenspaces.
- The condition is used by [[Exact symmetry discovery for an unknown bounded-index subgroup has minimax-optimal risk in polynomial time]].

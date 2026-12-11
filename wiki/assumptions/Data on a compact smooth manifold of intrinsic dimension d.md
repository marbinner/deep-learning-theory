---
type: assumption
summary: The inputs of a task lie on a compact smooth manifold of intrinsic dimension d embedded in the ambient space R^D, with d smaller than D.
axis: data
source: "[[wang2025expressive]]"
locator: "Section 4"
review: draft
---

The inputs of a task lie on a compact smooth manifold $\mathcal{M}$ of intrinsic dimension $d$ embedded in the ambient space $\mathbb{R}^D$, with $d < D$. The target is a function of the point on $\mathcal{M}$ that the input names, so the task has the low-dimensional structure that the [[Manifold hypothesis (definition)|manifold hypothesis]] posits.

```quote
Let $\mathcal{M}$ be a compact, $d$-dimensional smooth manifold in $\mathbb{R}^{D}$, with a regular atlas $\{(U_{i},\phi_{i})\}_{i\in[E]}$ (Definition 4.7).
```

> [!notation]
> - $\mathcal{M}$ — the compact smooth manifold that the inputs of the task lie on.
> - $D$ — the ambient dimension: the dimension of the space $\mathbb{R}^D$ in which the manifold is embedded.

## Remarks

- The source states the condition inside the statement of its Theorem 4.8 rather than as a numbered assumption; this note gives it a name of its own so that results can cite it.
- The assumption is about where the inputs live, not about a distribution on them: [[wang2025expressive]] measures the approximation error uniformly over $\mathcal{M}$ and says nothing about a density on it.
- [[Data on a manifold of intrinsic dimension d]] is the same idea with the source's own estimate of the dimension from nearest-neighbour distances; this note is the geometric condition alone.
- The ambient dimension $D$ still enters the network: each expert is a function of the ambient input, and [[wang2025expressive]] suggests an encoder that maps $\mathbb{R}^D$ to $\mathbb{R}^d$ to keep the experts low-dimensional (Section 4.3).
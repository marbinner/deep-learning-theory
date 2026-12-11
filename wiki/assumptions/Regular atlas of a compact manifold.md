---
type: assumption
summary: A compact smooth manifold has a finite atlas of charts whose coordinate maps are smooth of order above half the ambient dimension plus three halves.
axis: target
source: "[[wang2025expressive]]"
locator: "Definition 4.7"
review: draft
---

The charts $\{(U_i, \psi_i)\}_{i \in [E]}$ of a finite atlas of the compact smooth manifold $\mathcal{M}$ are regular: each coordinate map $\psi_i$, which sends the chart $U_i$ into the cube $[0,1]^d$, has smoothness exponent $\kappa(\psi_i) > (D+3)/2$, where $D$ is the ambient dimension and $\kappa(\psi_i)$ the smoothness exponent of [[wang2025expressive]], Eq. (3). The source writes the coordinate map as `\phi`; here it is $\psi$, because $\varphi$ is the activation function in this wiki, and the condition is the source's Definition 4.7.

```quote
A atlas $\{(U_{i},\phi_{i})\}_{i\in[E]}$ of compact manifold $\mathcal{M}$ is called regular, if each map $\phi_{i}$ has the smoothness $\kappa(\phi_{i})>\frac{D+3}{2}$.
```

> [!notation]
> - $U_i$ — the $i$-th chart of the atlas of $\mathcal{M}$: the open set on which the coordinate map $\psi_i$ is defined.
> - $\psi_i$ — the coordinate map of the $i$-th chart, sending the chart $U_i$ of the manifold into $[0,1]^d$: the source writes it `\phi`, which this wiki renames because $\varphi$ is the activation function.
> - $\kappa(\psi_i)$ — the smoothness exponent of the chart map: the largest order of derivative that is continuous on the chart, as in [[Smoothness exponent]].
> - $E$ — the number of charts of the atlas: the count of regions the atlas partitions the manifold into, which the shallow result matches with one expert per chart.
> - $\mathcal{M}$ — the compact smooth manifold that the charts cover.
> - $D$ — the ambient dimension: the dimension of the space $\mathbb{R}^D$ in which the manifold is embedded.
> - $\mathcal{C}^r$ — the class of functions with $r$ continuous derivatives, as the [[Target with bounded derivatives up to order s]] assumption uses it.

## Remarks

- The source defines regularity in Definition 4.7 of [[wang2025expressive]]; the smoothness exponent is defined in its Eq. (3) as the supremum of the orders $r$ with $f \in \mathcal{C}^r$.
- Every compact smooth manifold admits such an atlas: the source's Example 4.6 produces one whose charts are linear, hence of smoothness $\infty$; the condition rules out no manifold, it only fixes the atlas that the construction uses.
- [[wang2025expressive]]'s Corollary 4.9 needs less: charts that are linear, called highly regular there, drop the chart term from the error bound.
- The condition is on the atlas, not on the target: the target may be any function on $\mathcal{M}$, and the charts are what the routing mechanism has to approximate.
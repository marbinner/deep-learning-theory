---
type: assumption
summary: The target is a composition of L low-dimensional subfunctions, each defined on a chart region of a factor manifold, so that the target has E^L pieces but only LE subfunctions.
axis: target
source: "[[wang2025expressive]]"
locator: "Section 5.1, Eqs. (4) and (5)"
review: draft
---

The target $f^\star$ on a product manifold $\mathcal{M} = \mathcal{M}_1 \times \cdots \times \mathcal{M}_L$ has the form

$$f^\star(\bm{x}) = f_{\mathrm{out}}\bigl(f_{1,i_1}(\bm{x}_1), \ldots, f_{L,i_L}(\bm{x}_L)\bigr), \qquad i_l \in \{j \in [E] : \bm{x}_l \in U_{l,j}\},$$

where each factor $\mathcal{M}_l$ is covered by $E$ charts $U_{l,j}$ with coordinate maps $\psi_{l,j}$, each subfunction $f_{l,i}$ depends only on the coordinates $\bm{x}_l$ of its factor, and $f_{\mathrm{out}}$ composes their outputs. The target has $E^L$ pieces, one per choice of chart in each factor, but only $LE$ subfunctions: the structure is [[Compositional functions|compositional]] and sparse. Each subfunction is high-order smooth inside its chart, while $f^\star$ itself may be only low-order smooth at the interfaces between pieces.

```quote
$$\begin{gathered}f(\bm{x})=f_{\rm out}(f_{1,i_{1}}(\bm{x}_{1}),f_{2,i_{2}}(\bm{x}_{2}),\cdots,f_{L,i_{L}}(\bm{x}_{L})),\quad\text{where}\\i_{l}\in\{j\in[E]:\bm{x}_{l}\in U_{l,j}\},\ \forall l\in[L].\end{gathered}$$ [...] Let a function $f:\mathcal{M}\to\mathbb{R}$, and $\{(U_{\alpha},\phi_{\alpha})\}_{\alpha\in\mathcal{A}}$ be a smooth atlas of $\mathcal{M}$. Its smoothness $\kappa(f)$ is defined by $\kappa(f):=\inf_{\alpha\in\mathcal{A}}\kappa(f\circ\phi_{\alpha}^{-1})$, where the smoothness of each $f\circ\phi_{\alpha}^{-1}$ is defined as Equation (3). [...] Although each subfunction may have high-order smoothness ($\kappa(f_{l,i})\gg 1$), the composite function $f$ can exhibit only low-order smoothness (e.g., $\kappa(f)=0,1$) due to low-order regularity at the interfaces between adjacent regions.
```

> [!notation]
> - $f_{\mathrm{out}}$ — the function that composes the outputs of the subfunctions; the source takes it to be the identity.
> - $U_{l,i}$ — the $i$-th chart of the $l$-th factor manifold.
> - $\mathcal{M}$ — the product manifold $\mathcal{M}_1 \times \cdots \times \mathcal{M}_L$ on which the target is defined.
> - $\bm{x}$ — the input of the target: a point of the product manifold, written as the tuple of its coordinates in each factor.
> - $E$ — the number of charts of the atlas of each factor, equal across the factors by the source's convention.
> - $\psi_{l,j}$ — the coordinate map of the $j$-th chart of the $l$-th factor: the source writes it `\phi`, which this wiki renames because $\varphi$ is the activation function.

## Remarks

- The source defines the class in Section 5.1 of [[wang2025expressive]], Eq. (5), after the warm-up Eq. (4) on $E^L$ unit cubes; Theorems 5.2 and 5.3 are stated for it. The source writes the target as `f` and the coordinate maps as `\phi`; here the target is $f^\star$ and the coordinate maps $\psi$.
- The subfunctions agree on overlapping charts, $f_{l,i}(\bm{x}_l) = f_{l,j}(\bm{x}_l)$ on $U_{l,i} \cap U_{l,j}$, so that $f^\star$ is well defined (footnote 1 of the source).
- The class is the source's formalisation of a task that decomposes into subtasks: its Example 5.1 reads the factors as a math domain and a language domain, and the pieces as the combinations of the two.
- The condition is on the target, not on the network: [[wang2025expressive]]'s Theorem 5.2 builds the network that approximates such an $f^\star$, and the number of pieces $E^L$ grows exponentially in the depth of the network.
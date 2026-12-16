---
type: definition
kind: quantity
summary: The Frobenius norm of the difference between the matrix of pairwise graph distances and its counterpart after rewiring.
source: "[[barbero2024locality]]"
locator: "Section 5"
review: draft
---

For a finite connected undirected graph $G$ and a rewiring map $\mathcal{R}$ that produces a graph $\mathcal{R}(G)$ on the same nodes, the **graph-distance deviation** of the rewiring is

$$\lVert D_G - D_{\mathcal{R}(G)} \rVert_{\mathrm{F}},$$

where $D_G$ is the matrix of pairwise shortest-path distances of $G$, with entry $\operatorname{dist}_G(v,z)$ at nodes $v$ and $z$, and $\lVert \cdot \rVert_{\mathrm{F}}$ is the Frobenius norm. The source treats this quantity as a proxy for how well the rewiring preserves the locality of the input graph.

> [!notation]
> - $G$ — the input graph, a finite connected undirected graph.
> - $\mathcal{R}$ — the rewiring operation, which alters the connectivity of $G$ while keeping its nodes.
> - $D_G$ — the matrix of pairwise shortest-path distances of $G$.
> - $\operatorname{dist}_G$ — the shortest-path distance between two nodes of $G$.
> - $v$, $z$ — nodes of $G$.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

```quote
We propose to investigate $\|\mathcal{D}_{\mathsf{G}}-\mathcal{D}_{\mathcal{R}(\mathsf{G})}\|_{F}$, where $\|\cdot\|_{F}$ is the Frobenius norm and $\mathcal{R}(\mathsf{G})$ is either a baseline spectral rewiring, or our LASER-framework. We treat this quantity as a proxy for how well a rewiring framework is able to preserve the inductive bias given by the input graph.
```

## Remarks

The source writes the distance matrix with a calligraphic `D`, which the wiki reserves for the data distribution; this note writes it $D_G$ and its entry as $\operatorname{dist}_G(v,z)$. The quantity is a proxy for locality, not a measure of prediction accuracy or of whether two nearby neighborhoods remain distinguishable after rewiring.

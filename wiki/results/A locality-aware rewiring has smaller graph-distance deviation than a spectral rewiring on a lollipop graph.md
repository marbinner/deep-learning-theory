---
type: result
summary: On a lollipop graph with a sufficiently large clique, a single LASER snapshot with density chosen from the chain length has graph-distance deviation no larger than a spectral rewiring that adds the highest-effective-resistance edge.
rigor: proved
kind: proposition
provenance: published
source: "[[barbero2024locality]]"
locator: "Proposition A.2 in Appendix A (Proposition 5.2 in the main text), and Eq. (11)"
assumes: ["[[Lollipop graph]]", "[[Locality-aware sequential rewiring]]"]
independent-of: [target, initialization, objective, algorithm, regime]
quantity: ["[[Graph-distance deviation of a rewiring]]"]
review: draft
---

Let $G$ be a [[Lollipop graph|lollipop graph]] composed of a chain of length $c$ attached to a clique of size $q$, with $q$ sufficiently large. Let $\mathcal{R}$ be a spectral rewiring that adds an edge between nodes with the highest effective resistance. Then one can choose the density $\rho \in (0,1)$, as a function of $c$, such that LASER with a single snapshot and density $\rho$, on average adding a number of edges, gives a [[Graph-distance deviation of a rewiring|graph-distance deviation]] no larger than that of the spectral rewiring:

$$\lVert D_G - D_{\mathcal{R}(G)} \rVert_{\mathrm{F}} \ge \lVert D_G - D_{\mathrm{LASER}} \rVert_{\mathrm{F}},$$

where $D_{\mathcal{R}(G)}$ is the matrix of pairwise shortest-path distances of the graph produced by $\mathcal{R}$ and $D_{\mathrm{LASER}}$ that of the graph produced by the single-snapshot LASER rewiring.

> [!notation]
> - $G$ — the lollipop graph.
> - $c$ — the length of the chain; the source writes it $L$.
> - $q$ — the size of the clique; the source writes it $n$.
> - $\mathcal{R}$ — the spectral rewiring that adds an edge between nodes with the highest effective resistance.
> - $\rho$ — the density parameter of LASER.
> - $D_G$ — the matrix of pairwise shortest-path distances of $G$; $D_{\mathcal{R}(G)}$ and $D_{\mathrm{LASER}}$ denote the same matrix after the spectral and LASER rewirings.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

```quote
Let $\mathsf{G}$ be a ‘lollipop’ graph composed of a chain of length $L$ attached to a clique of size $n$ sufficiently large. Consider a spectral rewiring $\mathcal{R}$ which adds an edge between nodes with the highest effective resistance. We can choose the factor $\rho\in(0,1)$ as a function of $L$ so that LASER with a single snapshot, on average, adds a number of edges that guarantees:

$$\|\mathcal{D}_{\mathsf{G}}-\mathcal{D}_{\mathcal{R}(\mathsf{G})}\|_{F}\geq\|\mathcal{D}_{\mathsf{G}}-\mathcal{D}_{\textbf{LASER }}\|_{F}.$$
```

## Proof

The source proves it in Appendix A, Proposition A.2. In the source's letters, for a chain of length $L \ge 8$ and an average of $k \in (0, \sqrt{L}/2)$ added edges on the chain, it chooses $\rho = k/(2L)$ (the proposition states the sufficient form $\rho \le 1/(2\sqrt{L})$), bounds the spectral rewiring's deviation below by $\sqrt{(n-1)(L-1)^2+(L-2)^2}$ and LASER's above by $\sqrt{L^2k^2+nL(k+1)^2}$, and shows that the former is at least the latter whenever the clique size $n$ satisfies Eq. (11) of the source.

## Remarks

The comparison is between one spectral rewiring that adds the highest-effective-resistance edge and a LASER snapshot whose density is chosen so that it adds only a number of edges growing small with the chain length; the proposition does not compare the two methods at an equal number of added edges. The statement holds on the lollipop graph and does not say what a message-passing network predicts on it. The source writes the chain length as `L`, the clique size as `n` and the distance matrix as $\mathcal{D}$; this note writes $c$, $q$ and $D$.

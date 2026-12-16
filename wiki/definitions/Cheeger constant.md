---
type: definition
kind: quantity
summary: "The smallest ratio of the number of edges crossing a cut to the smaller volume of its two sides, a measure of how little effort is needed to disconnect the graph."
source: "[[digiovanni2023oversquashing]]"
locator: "Definition 2.2"
review: draft
---

For a graph $G$ as in [[Message-passing network with residual and aggregation weights]], the **Cheeger constant** is

$$\mathrm{Ch}(G) := \min_{U \subset V} \frac{\lvert\{(u,v) \in E : u \in U, v \in V \setminus U\}\rvert}{\min\big(\operatorname{vol}(U), \operatorname{vol}(V \setminus U)\big)},$$

where $\operatorname{vol}(U) = \sum_{u \in U} \operatorname{deg}(u)$ is the sum of the degrees of the nodes in $U$.

> [!notation]
> - $U$ — a subset of the nodes of $G$.
> - $\operatorname{deg}(u)$ — the degree of node $u$ in $G$; the source writes it `d_u`.
> - $\operatorname{vol}(U)$ — the volume of $U$, the sum of the degrees of its nodes.
> - $\mathrm{Ch}(G)$ — the Cheeger constant of $G$; the source writes it `\mathsf{h}_{\mathsf{Cheeg}}`.

```quote
For a graph $\mathsf{G}$, the Cheeger constant is
$$\mathsf{h}_{\mathsf{Cheeg}}=\min_{\mathsf{U}\subset\mathsf{V}}\frac{\lvert\{(u,v)\in\mathsf{E}:u\in\mathsf{U},v\in\mathsf{V}\setminus\mathsf{U}\}\rvert}{\min(\mathrm{vol}(\mathsf{U}),\mathrm{vol}(\mathsf{V}\setminus\mathsf{U}))},$$
where $\mathrm{vol}(\mathsf{U})=\sum_{u\in\mathsf{U}}d_{u}$, with $d_{u}$ the degree of node $u$.
```

## Remarks

The source notes that a small Cheeger constant means that the graph has two communities separated by few edges, so information crossing between them is over-squashed; the source relates the constant to the spectral gap by the Cheeger inequality.

---
type: result
summary: A one-layer MinAgg GNN that computes the Bellman-Ford update within $\varepsilon/20$ on the fixed set of eight small path graphs computes one-step distances on every graph to within relative and additive $\varepsilon$.
rigor: proved
kind: theorem
provenance: published
source: "[[nerem2025graph]]"
locator: "Theorem 2.2"
assumes: ["[[Training on the fixed set of eight small path graphs]]"]
independent-of: [target, initialization, objective, algorithm, regime]
shows: []
quantity: []
uses: []
models: []
architectures: ["[[Graph neural networks]]"]
about: ["[[Extrapolation of neural networks]]"]
supports: ["[[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]]"]
review: draft
---

Let $0 < \varepsilon < 1$. If, on every graph $G$ of the fixed set $\mathscr{H}_{\mathrm{small}}$ of eight small path graphs and every node $u$ of $G$, a one-layer MinAgg GNN $\mathcal{A}_\theta$ computes a node feature with

$$|h_u^{(1)}(G) - z_u(\Gamma(G))| < \frac{\varepsilon}{20},$$

where $\Gamma$ is one step of the Bellman-Ford algorithm and $z_u$ is the input feature of $u$, then on any graph $G_2$ and every node $v$ of it

$$(1-\varepsilon)\, z_v(\Gamma(G_2)) - \varepsilon \le h^{(1)}_v(G_2) \le (1+\varepsilon)\, z_v(\Gamma(G_2)) + \varepsilon .$$

> [!notation]
> - $\mathcal{A}_\theta$ — the one-layer MinAgg GNN with parameters $\theta$.
> - $\Gamma$ — one step of the Bellman-Ford algorithm.
> - $\mathscr{H}_{\mathrm{small}}$ — the fixed set of eight small path graphs the GNN is trained on.
> - $G$ — an input graph, one of the training graphs or an arbitrary test graph.
> - $G_2$ — a second input graph, on which the bound is then claimed.
> - $u$, $v$ — nodes of a graph.
> - $z_v$ — the input feature of the node $v$.
> - $h_v^{(1)}(G)$ — the feature of $v$ computed by the one-layer network on $G$.
> - $\varepsilon$ — the accuracy of the approximation.

```quote
Let $0<\epsilon<1$. If $\forall G\in\mathscr{H}_{\mathrm{small}}$ and $\forall u\in V(G)$, a 1-layer GNN $\mathcal{A}_{\theta}$ with update given by Eq. 4 computes a node feature satisfying $|h_{u}^{(1)}(G)-x_{u}(\Gamma(G))|<\frac{\epsilon}{20}$, then for any $G^{\prime}\in\mathscr{G}$ and $v\in V(G^{\prime})$ [...] This theorem shows that if the GNN in Eq. 4 achieves low loss on $\mathscr{H}_{\mathrm{small}}$ then it must implement the $\Gamma$ operator (a BF step) up to proportionally small error.
```

## Proof

In the source, Section 2.2 and its proof sketch: the ReLU activation divides the input space into half-spaces, so the output on any input graph is one of four possible linear functions of the input; the eight training graphs cover all these cases, so a small error forces the network to the Bellman-Ford update with the weights close to the ones that implement it.

## Remarks

- The theorem is the one-layer, one-step version of [[A MinAgg GNN trained to a low regularized loss on a small training set implements Bellman-Ford steps on every graph]], and the same argument for [[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]] on the shortest-path task.
- The training set $\mathscr{H}_{\mathrm{small}}$ is eight fixed path graphs of one or two edges, chosen by the source, as [[Training on the fixed set of eight small path graphs]] records; it is not the constructed set of $K+1$-edge path graphs that [[A MinAgg GNN trained to a low regularized loss on a small training set implements Bellman-Ford steps on every graph]] trains on.
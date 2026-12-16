---
type: result
summary: An L-layer MinAgg GNN whose L0-regularized loss on a training set containing the constructed path graphs is within a small tolerance of its global minimum implements K Bellman-Ford steps on every graph to within proportional error.
rigor: proved
kind: theorem
provenance: published
source: "[[nerem2025graph]]"
locator: "Theorem 2.3"
assumes: ["[[Loss within epsilon of the sparsity-regularized global minimum]]", "[[Training on a small fixed set of graphs]]"]
independent-of: [target, initialization, objective, regime]
shows: []
quantity: []
uses: []
models: []
architectures: ["[[Graph neural networks]]"]
about: ["[[Extrapolation of neural networks]]"]
supports: ["[[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]]"]
review: draft
---

Let the training set $\mathscr{G}_{\mathrm{train}}$ have $M$ reachable nodes in total and contain the constructed set $\mathscr{G}_K$ of [[Training on a small fixed set of graphs|small fixed path graphs]], and let $L \ge K > 0$. If an $L$-layer MinAgg GNN $\mathcal{A}_\theta$ with $m$-layer MLPs achieves a loss $\mathcal{L}_{\mathrm{reg}}(\mathscr{G}_{\mathrm{train}}, \mathcal{A}_\theta)$ within $\varepsilon$ of its global minimum, with $0 < \varepsilon < \zeta < 1/(2M(mL + mK + K))$, then on any graph $G$ the features satisfy

$$(1 - M\varepsilon)\, z_v(\Gamma^K(G)) \le h_v^{(L)}(G) \le (1 + M\varepsilon)\, z_v(\Gamma^K(G))$$

for all $v \in V(G)$, where $\Gamma^K$ is $K$ steps of the Bellman-Ford algorithm and $z_v$ is the input feature of $v$.

> [!notation]
> - $\mathcal{A}_\theta$ — the MinAgg GNN with parameters $\theta$.
> - $\Gamma^K$ — the operator that computes $K$ steps of Bellman-Ford on a graph.
> - $G$ — the input graph.
> - $V(G)$ — the set of nodes of the graph $G$.
> - $v$ — a node of the graph $G$.
> - $z_v$ — the input feature of the node $v$.
> - $h_v^{(L)}(G)$ — the feature of $v$ computed by the $L$-layer network on $G$.
> - $\varepsilon$ — how close the fitted loss is to its global minimum.
> - $\zeta$ — the weight of the $L_0$ sparsity penalty.
> - $M$ — the total number of reachable nodes in the training set.

```quote
Consider a training set $\mathscr{G}_{\mathrm{train}}$ with $M$ total reachable nodes and $\mathscr{G}_{K}\subset\mathscr{G}_{\mathrm{train}}.$ For $L\geq K>0$, if an $L$-layer MinAgg GNN $\mathcal{A}_{\theta}$ with $m$-layer MLPs achieves a loss $\mathcal{L}_{\mathrm{reg}}(\mathcal{G}_{\mathrm{train}},\mathcal{A}_{\theta})$ within $\epsilon$ of its global minimum, where ${0<\epsilon<\eta<\frac{1}{2M(mL+mK+K)}}$, then on any $G\in\mathscr{G}$ the features computed by the MinAgg GNN satisfy [...] for all $v\in V(G).$ This theorem shows that low regularized loss implies that an $L$ layer MinAgg GNN correctly implements $\Gamma^{K}$ (i.e., $K$-steps of BF), where the error in implementing this operator is proportional to the distance of the loss from optimal.
```

## Proof

In the source, Section 2.3 and its proof sketch: the ReLU activation divides the input space into half-spaces, so the output on any input graph is one of finitely many linear functions of the input; the constructed training set covers all these cases, so a loss within $\varepsilon$ forces the network to the sparse implementation of $K$ Bellman-Ford steps, and the bound on the loss then bounds the multiplicative error on every graph.

## Remarks

- The theorem is the source's proof that [[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]] holds on the shortest-path task with a guarantee that holds on every graph, not only on graphs of the training sizes: the min aggregation encodes the Bellman-Ford update, so the MLP modules only need to learn a linear step.
- The guarantee is about the minimum of the $L_0$-regularized loss and not about the optimizer: the source's experiments reach it with $L_1$-regularized gradient descent, and the unregularized model does not ([[The test error of an L1-regularized two-step MinAgg GNN on Erdos-Renyi graphs does not grow from 100 to 1000 nodes]]).
- The bound grows with $M$, the total number of reachable nodes in the training set, so the strongest bound is at the smallest training set that contains $\mathscr{G}_K$ (Section 2.3).
- The one-layer, one-step version of the same argument is [[A one-layer MinAgg GNN trained on eight small path graphs computes one Bellman-Ford step on every graph]].
---
type: assumption
summary: The training set is the fixed set of eight small path graphs, four with one edge and four with two, that the source defines for the toy example of Theorem 2.2.
axis: data
source: "[[nerem2025graph]]"
locator: "Section 2.2"
review: draft
---

The training set is the fixed set $\mathscr{H}_{\mathrm{small}} = \mathscr{H}_0 \cup \mathscr{H}_1$ of eight small path graphs, each of one or two edges: $\mathscr{H}_0$ is four one-edge path graphs and $\mathscr{H}_1$ is four two-edge path graphs, each with one edge weight drawn by the source, where the source's Figure 2 defines the path graphs by their number of edges. The labeled training set pairs each graph with the output of one step of the Bellman-Ford algorithm on it.

> [!notation]
> - $\mathscr{H}_{\mathrm{small}}$ — the fixed set of eight small path graphs the GNN is trained on.
> - $\mathscr{H}_0$, $\mathscr{H}_1$ — the four one-edge and the four two-edge path graphs of $\mathscr{H}_{\mathrm{small}}$.
> - $\Gamma$ — one step of the Bellman-Ford algorithm, which labels the training set.

```quote
Now, let’s consider training this model using a small collection of eight graphs, each a path consisting of just one or two edges. Specifically, let $\mathscr{H}_{\mathrm{small}}=\mathscr{H}_{0}\cup\mathscr{H}_{1}$ with $\mathscr{H}_{0}={\{P_{1}^{(0)}(a_{i}):i\in\{1,\dots,4\}\}}$ and $\mathscr{H}_{1}={\{P^{(1)}_{2}(a_{i},0):i\in\{5,\dots,8\}\}}$ where $P^{(m)}_{k}$ denotes a path graph as defined in Fig. 2. The labeled training set is then $\mathcal{H}_{\mathrm{small}}={\{(G,\Gamma(G)):G\in\mathscr{H}_{\mathrm{small}}\}}$.
```

## Remarks

- The condition is the data half of [[A one-layer MinAgg GNN trained on eight small path graphs computes one Bellman-Ford step on every graph]]: Theorem 2.2 is stated for $\mathscr{H}_{\mathrm{small}}$, and its proof counts the half-spaces the ReLU activation cuts the input space into, which these eight graphs cover.
- It is not the condition of [[Training on a small fixed set of graphs]], which describes the training set of Theorem 2.3: that theorem's training set is the constructed set of $K+1$-edge path graphs, a different set of graphs.
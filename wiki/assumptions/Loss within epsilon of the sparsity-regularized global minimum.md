---
type: assumption
summary: The fitted parameters are within $\varepsilon$ of the global minimum of the $L_0$-regularized training loss, with $0 < \varepsilon < \zeta < 1/(2M(mL + mK + K))$.
axis: algorithm
source: "[[nerem2025graph]]"
locator: "Theorem 2.3 and Eq. (7)"
review: draft
---

The fitted parameters $\theta$ of the network achieve a loss

$$\mathcal{L}_{\mathrm{reg}}(\mathscr{G}_{\mathrm{train}}, \mathcal{A}_\theta) = \mathcal{L}_{\mathrm{MAE}}(\mathscr{G}_{\mathrm{train}}, \mathcal{A}_\theta) + \zeta \lVert \theta \rVert_0$$

within $\varepsilon$ of its global minimum, where $\mathcal{L}_{\mathrm{MAE}}$ is the mean absolute error of the predictions on the reachable nodes of the training graphs, $\zeta$ is the sparsity weight, and $M$ is the total number of reachable nodes in the training set. The tolerance satisfies $0 < \varepsilon < \zeta < 1/(2M(mL + mK + K))$, with $m$ the width of the MLPs of the $L$-layer MinAgg GNN and $K$ the number of Bellman-Ford steps the network is to implement.

> [!notation]
> - $\mathcal{L}_{\mathrm{reg}}$ — the $L_0$-regularized training loss: the mean absolute error plus $\zeta$ times the number of non-zero parameters.
> - $\mathcal{L}_{\mathrm{MAE}}$ — the mean absolute error of the node features on the reachable nodes of the training graphs.
> - $\mathscr{G}_{\mathrm{train}}$ — the training set of graphs.
> - $\mathcal{A}_\theta$ — the MinAgg GNN with parameters $\theta$.
> - $\zeta$ — the weight of the $L_0$ sparsity penalty; the source writes `\eta`.
> - $\varepsilon$ — how close the fitted loss is to its global minimum.
> - $M$ — the total number of nodes reachable from the source over the training set.

```quote
Consider a training set $\mathscr{G}_{\mathrm{train}}$ with $M$ total reachable nodes and $\mathscr{G}_{K}\subset\mathscr{G}_{\mathrm{train}}.$ For $L\geq K>0$, if an $L$-layer MinAgg GNN $\mathcal{A}_{\theta}$ with $m$-layer MLPs achieves a loss $\mathcal{L}_{\mathrm{reg}}(\mathcal{G}_{\mathrm{train}},\mathcal{A}_{\theta})$ within $\epsilon$ of its global minimum, where ${0<\epsilon<\eta<\frac{1}{2M(mL+mK+K)}}$ [...]
```

## Remarks

- The condition is about the run and not about the optimizer that reaches it: it says the fitted loss is near the global minimum of the regularized objective, and says nothing about how. The source's experiments reach it with $L_1$-regularized gradient descent and report that the $L_1$-regularized model's $L_0$-regularized error falls below the threshold of [[A MinAgg GNN trained to a low regularized loss on a small training set implements Bellman-Ford steps on every graph]] (Section 3 and Figure 6).
- The condition is weaker than [[Exact minimizer of the training objective]]: an exact minimizer meets it for every $\varepsilon$ below $\zeta$, and the bound of the theorem degrades as $\varepsilon$ grows towards $\zeta$.
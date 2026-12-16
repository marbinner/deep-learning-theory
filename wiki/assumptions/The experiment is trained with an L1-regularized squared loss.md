---
type: assumption
summary: The experiment trains on the L1-regularized squared error on the reachable nodes of the training graphs plus the L1 norm of the parameters, with the unregularized squared error as its comparison.
axis: objective
source: "[[nerem2025graph]]"
locator: "Eq. (8)"
review: draft
---

The experiment trains on the loss

$$\mathcal{L}_{\mathrm{MSE},L_{1}} = \frac{1}{|\mathscr{G}_{\mathrm{train}}|^{\star}} \sum_{G \in \mathscr{G}_{\mathrm{train}}} \sum_{v \in V^{\star}(G)} \big(z_v(\Gamma^K(G)) - h_v^K(G)\big)^2 + \lVert \theta \rVert_1,$$

the mean squared error of the $K$-step predictions on the reachable nodes of the training graphs plus the L1 norm of the parameters, and trains a comparison model on the unregularized squared error $\mathcal{L}_{\mathrm{MSE}}$ alone. The source calls $\mathcal{L}_{\mathrm{MSE},L_{1}}$ a practical proxy for the $L_0$-regularized loss $\mathcal{L}_{\mathrm{reg}}$ of [[Loss within epsilon of the sparsity-regularized global minimum]].

> [!notation]
> - $\mathcal{L}_{\mathrm{MSE}}$ — the unregularized squared error of the comparison model.
> - $\mathscr{G}_{\mathrm{train}}$ — the training set of the experiment; see [[The experiment trains on the two-step path graphs of the source]].
> - $G$ — a training graph of the experiment.
> - $v$ — a node of the training graph $G$.
> - $\Gamma$ — one step of the Bellman-Ford algorithm; $\Gamma^K$ its $K$-fold composition.
> - $z_v$ — the input feature of the node $v$; $z_v(\Gamma^K(G))$ is its $K$-step Bellman-Ford feature, the label the network is trained on.
> - $h_v$ — the feature the network computes on the node $v$; $h_v^K$ its $K$-step feature.
> - $V^{\star}$ — the reachable nodes of a graph; the source writes the star above the letter.
> - $\mathcal{A}_\theta$ — the MinAgg GNN with parameters $\theta$; $\lVert \theta \rVert_1$ is the L1 norm of those parameters, the sparsity penalty.

```quote
We now empirically show how to find such a low-loss trained model by applying gradient descent to a $L_{1}$-regularized loss $\mathcal{L}_{\mathrm{MSE},L_{1}}$ given by [...] This training loss $\mathcal{L}_{\mathrm{MSE},L_{1}}$ is a practical proxy for the $L_{0}$ regularized loss $\mathcal{L}_{\mathrm{reg}}$. [...] To see the effect of sparsity regularization ($L_{1}$-term), we also train a comparison model using the unregularized loss $\mathcal{L}_{\mathrm{MSE}}$.
```

## Remarks

- The condition is the objective the experiment of [[The test error of an L1-regularized two-step MinAgg GNN on Erdos-Renyi graphs does not grow from 100 to 1000 nodes]] trains on: the source applies gradient descent to this loss and reports that the $L_1$-regularized model finds sparse, generalizable solutions for Bellman-Ford while the unregularized one does not (Section 3).
- The L1 term is a proxy, not the $L_0$ penalty of [[Loss within epsilon of the sparsity-regularized global minimum]]: the source's theorems are about the minimum of the $L_0$-regularized loss, and this experiment reaches a low value of it through the L1-regularized loss.
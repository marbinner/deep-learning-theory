---
type: assumption
summary: The experiment is trained by gradient descent on the L1-regularized squared loss, on the training set of two-step path graphs the source constructs for it.
axis: algorithm
source: "[[nerem2025graph]]"
locator: "Eq. (8) and Section 3"
review: draft
---

The source finds the low-loss trained model by applying gradient descent to the $L_1$-regularized loss $\mathcal{L}_{\mathrm{MSE},L_{1}}$ of [[The experiment is trained with an L1-regularized squared loss]], on the training set $\mathscr{G}_{\mathrm{train}}$ it constructs for the experiment: $\mathscr{G}_K$ with $K = 2$, together with four three-node path graphs initialized at step zero of the Bellman-Ford algorithm and four five-node path graphs initialized at step two.

> [!notation]
> - $\mathscr{G}_{\mathrm{train}}$ — the training set of the experiment.
> - $\mathscr{G}_K$ — the constructed set of $K+1$-edge path graphs of [[Training on a small fixed set of graphs]], with $K = 2$ here.

```quote
We now empirically show how to find such a low-loss trained model by applying gradient descent to a $L_{1}$-regularized loss $\mathcal{L}_{\mathrm{MSE},L_{1}}$ given by [...] $\mathscr{G}_{\mathrm{train}}$ consists of $\mathscr{G}_{K}$ where $K=2$ as well as four three-node path graphs initialized at step zero of BF and four five-node path graphs initialized at step two of BF.
```

## Remarks

- The condition is the algorithm the experiment of [[The test error of an L1-regularized two-step MinAgg GNN on Erdos-Renyi graphs does not grow from 100 to 1000 nodes]] uses: the source says it applies gradient descent to the $L_1$-regularized loss to find a model with a low $L_0$-regularized loss (Section 3).
- The source reports the optimizer of its additional experiments in Appendix D — AdamW with a learning rate of $0.001$ — but the main experiment of Section 3 is described as gradient descent on the $L_1$-regularized loss; the condition names what the source states of the experiment the result reports.
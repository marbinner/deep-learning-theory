---
type: assumption
summary: The experiment trains on the constructed two-step path graphs of the source, $\mathscr{G}_K$ with $K=2$ plus eight further path graphs that give examples of the first and last Bellman-Ford steps.
axis: data
source: "[[nerem2025graph]]"
locator: "Section 3"
review: draft
---

The training set of the experiment is $\mathscr{G}_{\mathrm{train}} = \mathscr{G}_K$ with $K = 2$ — the constructed set of [[Training on a small fixed set of graphs|small fixed path graphs]] — together with four three-node path graphs initialized at step zero of the Bellman-Ford algorithm and four five-node path graphs initialized at step two. The source adds the eight further graphs to give examples for the initial and the final two steps of the algorithm, and observes that the expanded set eases model convergence.

> [!notation]
> - $\mathscr{G}_{\mathrm{train}}$ — the training set of the experiment.
> - $\mathscr{G}_K$ — the constructed set of $K+1$-edge path graphs of [[Training on a small fixed set of graphs]], with $K = 2$ here.

```quote
$\mathscr{G}_{\mathrm{train}}$ consists of $\mathscr{G}_{K}$ where $K=2$ as well as four three-node path graphs initialized at step zero of BF and four five-node path graphs initialized at step two of BF. We include these extra graphs to provide examples for the initial and final two steps of the BF algorithm. Empirically, we observe that this expanded training set eases model convergence.
```

## Remarks

- The condition is the data the experiment of [[The test error of an L1-regularized two-step MinAgg GNN on Erdos-Renyi graphs does not grow from 100 to 1000 nodes]] trains on: the source reports this training set in the metric definition of Section 3, and tests the trained models on graphs of 100, 500 and 1000 nodes that are not in it.
- It is [[Training on a small fixed set of graphs]] with the $K=2$ instance the experiment fixes and eight further graphs added; the source notes that extra examples beyond $\mathscr{G}_K$ dilute the training signal of [[A MinAgg GNN trained to a low regularized loss on a small training set implements Bellman-Ford steps on every graph]], but reports that for this experiment they ease convergence.
---
type: result
summary: A two-layer MinAgg GNN trained with the L1-regularized loss keeps its test error near 0.003 on Erdos-Renyi graphs from 100 to 1000 nodes, while the unregularized model's error triples when iterated.
rigor: empirical
provenance: published
source: "[[nerem2025graph]]"
locator: "Section 3, Table 1"
assumes: ["[[Message-passing GNN]]", "[[The experiment is trained with an L1-regularized squared loss]]", "[[The experiment is trained by gradient descent on the L1-regularized loss]]", "[[The experiment trains on the two-step path graphs of the source]]"]
unreported: [target, initialization, regime]
shows: []
quantity: []
uses: []
models: []
architectures: ["[[Graph neural networks]]"]
about: ["[[Extrapolation of neural networks]]"]
supports: ["[[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]]"]
review: draft
---

A two-layer MinAgg GNN with 64 hidden units, trained on two steps of the Bellman-Ford algorithm with the $L_1$-regularized squared loss on a small set of path graphs, reaches a low $L_0$-regularized loss and its test error on Erdős–Rényi graphs stays near 0.003 as the number of nodes grows from 100 to 500 to 1000, with expected degree 5. When the trained two-step network is used as a primitive and iterated three times to estimate six Bellman-Ford steps, the $L_1$-regularized model's test error does not accumulate, while the unregularized model's error grows by roughly a factor of three.

> [!notation]
> - $\mathcal{E}_{\mathrm{test}}$ — the test error of the network on a graph, as the source defines it.
> - $\mathcal{E}_{\mathrm{reg}}$ — the $L_0$-regularized loss on the training set, as the source defines it.

```quote
Table 1: Measuring $\mathcal{E}_{\mathrm{test}}$ as the number of nodes per graph increases. [...] For both models, there is little variation in $\mathcal{E}_{\mathrm{test}}$ as the graph size increases. However, for the iterated version of each model, $\mathcal{E}_{\mathrm{test}}$ for the model trained with $\mathcal{L}_{\mathrm{MSE},L_{1}}$ remains accurate, while the unregularized model shows a significantly larger test error when iterated 3 times (i.e, comparing third column with first column).
```

## Method

The source trains a two-layer MinAgg GNN with 64 hidden units on two steps of the Bellman-Ford algorithm over a small set of path graphs, with the $L_1$-regularized squared loss and with the unregularized squared loss, and tests each on Erdős–Rényi graphs of 100, 500 and 1000 nodes with expected degree 5. It reports the test error $\mathcal{E}_{\mathrm{test}}$ for a single forward pass (two Bellman-Ford steps) and for three iterations of the trained network (six steps), together with the $L_0$-regularized loss $\mathcal{E}_{\mathrm{reg}}$ on the training set (Section 3, Table 1 and Figure 8).

## Remarks

- The experiment is the evidence that the condition of [[Loss within epsilon of the sparsity-regularized global minimum]] is reachable in practice: the $L_1$-regularized model's $L_0$-regularized error falls below the threshold of [[A MinAgg GNN trained to a low regularized loss on a small training set implements Bellman-Ford steps on every graph]] and its test error stays low, while the unregularized model's does not.
- The comparison is between the $L_1$-regularized and the unregularized model at one training set and one architecture; the source does not report how the test error depends on the size or the composition of the training set beyond this.
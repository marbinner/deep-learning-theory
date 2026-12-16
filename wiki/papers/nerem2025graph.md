---
type: paper
title: "Graph neural networks extrapolate out-of-distribution for shortest paths"
authors: ["Robert R. Nerem", "Samantha Chen", "Sanjoy Dasgupta", "Yusu Wang"]
year: 2025
venue: "arXiv preprint arXiv:2503.19173"
arxiv: "2503.19173"
summary: A MinAgg GNN trained to a loss within a small tolerance of the sparsity-regularized minimum implements K Bellman-Ford steps on every graph with proportional error.
review: draft
---

## What it shows

- Defines the $L$-layer MinAgg GNN, whose layer update aggregates over the neighbours with a minimum of ReLU-MLP-transformed (node feature, edge weight) pairs, on graphs with non-negative edge weights whose total is below the distance threshold (Definition 2.1).
- Proves that a one-layer MinAgg GNN of the five-parameter toy form that computes the Bellman-Ford update within a small fraction of the Bellman-Ford update on a fixed set of eight small path graphs computes one-step distances on every graph to within relative and additive error (Theorem 2.2).
- Proves the main result: an $L$-layer MinAgg GNN whose $L_0$-regularized loss on a training set that contains the constructed set of $K+1$ path graphs is within a small tolerance of its global minimum, with the tolerance below the sparsity weight and the weight below a bound that depends on the training set, computes K steps of Bellman-Ford on every graph to within relative and additive error (Theorem 2.3); the loss minimum is attained exactly by a network that implements $K$ steps of Bellman-Ford with $mL + mK + K$ non-zero parameters.
- Shows experimentally that a two-layer MinAgg GNN trained on two steps of Bellman-Ford with the $L_1$-regularized squared loss reaches a low $L_0$-regularized loss, and its test error over graphs up to 1K nodes stays near 0.003 as the size grows, while the unregularized model's error grows about threefold when the trained two-step network is iterated three times (Section 3, Table 1).

## Limits

- The guarantee is about the minimum of the $L_0$-regularized loss, not about gradient descent: the paper shows the minimum can be reached with $L_1$-regularized gradient descent in its experiments, and the source itself raises the question of when low training loss guarantees out-of-distribution generalization for other tasks or architectures (Section 4).
- The bound on the relative error grows with the total number of reachable nodes in the training set, so the training set that gives the strongest bound is the small constructed set of $K+1$ path graphs (Section 2.3).
- The architecture is fixed by the result: min-aggregation with ReLU-MLP update and aggregation functions on graphs whose edge weights are fixed non-negative numbers (Definition 2.1).
- The theorems concern the shortest-path target and $K$ steps of Bellman-Ford; the iterative use of the trained network for longer paths is empirical (Section 4, Table 1).
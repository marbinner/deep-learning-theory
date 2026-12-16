---
type: paper
title: "Generalization Analysis of Message Passing Neural Networks on Large Random Graphs"
authors: [Sohir Maskey, Ron Levie, Yunseok Lee, Gitta Kutyniok]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2202.00645"
summary: Proves that mean-aggregation MPNNs on graphs sampled from random graph models (graphons) converge uniformly to continuous MPNNs and have a generalization bound that decreases with the average number of nodes.
review: draft
---

## What it shows

- Models graph classes as random graph models (graphons) with graphon signals on metric-measure spaces, and defines continuous message-passing neural networks (cMPNNs) as their continuum limits (Definitions 2.3, 2.4 and Section 2.4).
- Proves a uniform convergence bound: the expected squared sup-norm error between the pooled output of a mean-aggregation MPNN on a graph sampled from a graphon and the output of the corresponding cMPNN is bounded by `O(log(N)/N^{1/(D_chi+1)})`, uniformly over the class of MPNNs with bounded Lipschitz message and update functions and bounded biases (Theorem 3.1). Thus the error itself is `O(sqrt(log N) N^{-1/(2(D_chi+1))})`.
- Proves a non-asymptotic generalization bound for a graph classification task with graphs drawn from class-conditional random graph models: the expected squared generalization gap between the empirical and expected risks of the class of mean-aggregation MPNNs is bounded by a term of order `1/m` plus a model-complexity term times the expectation over graph sizes of `1/N + (1+log N)/N^{1/(D_chi+1)} + O(exp(-N)N^{3T-3/2})` (Theorem 3.3).
- Compares the bound with VC-dimension, Rademacher and PAC-Bayesian bounds in Table 1 and Section 3.2, and evaluates the bounds numerically on synthetic random graphs (Section 4).

## Limits

The data model assumes that graphs of each class are sampled from a graphon on a metric-measure space of finite Minkowski dimension, with Lipschitz kernel and signal and uniformly positive kernel degree. The MPNNs use mean aggregation. The bound depends on a constant with exponential dependence on depth and polynomial dependence on the Lipschitz constants of the message and update functions. The authors list the slower-than-observed decay in graph size, deformations of the random graph models and sparse graphs as limitations.

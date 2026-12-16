---
type: paper
title: "Short-Range Oversquashing"
authors: [Yaaqov Mishayev, Yonatan Sverdlov, Tal Amir, Nadav Dym]
year: 2025
venue: "Learning on Graphs (LoG)"
arxiv: "2511.20406"
summary: "Shows that over-squashing also arises at short range, with a task solvable in two iterations that needs feature dimensions growing with the number of sources, and separates the bottleneck mechanism from the vanishing-gradient one."
review: draft
---

## What it shows

- Studies a family of synthetic graph-transfer tasks — the [[Ring transfer task]] of Bodnar et al., further studied by Di Giovanni et al., together with the new Two-Radius and Generalized Two-Radius problems it introduces — that separate the two mechanisms usually mixed under over-squashing: the bottleneck effect, which it shows arises at short range, and the vanishing gradient, which it associates with long-range tasks (Theorems 1 and 2).
- The [[A ring transfer task needs r iterations but a feature dimension independent of r]] result: the ring task at radius $r$ needs $r$ message-passing iterations but is solved exactly by a network whose feature dimension does not depend on $r$, so the task does not suffer from the bottleneck effect.
- The Two-Radius bottleneck result (Theorem 2): the task on a graph with $n$ sources, $n$ targets and $k$ central nodes, all connected to every source and target, is solved exactly by an MPNN of two iterations, but any MPNN of any number of iterations whose features are stored in $b$-bit floating point needs intermediate dimensions at a central node summing to at least $\frac{n}{2b}\log_2(n/2)$, where $n$ is the number of sources and targets and $b$ the number of bits: the bottleneck grows with the number of sources while the radius stays at two.
- The Cheeger constant of the same family grows with the number of central nodes, at least $k/8$ for $k \le 2n$ central nodes (Theorem 3), so spectral and Cheeger criteria fail to flag a graph that the bottleneck theorem shows is hard; the source also reports that adding central nodes does not improve empirical performance, because permutation invariance makes the central nodes identical.
- Section 3 reviews the existing measures — problem radius, vanishing gradients, spectral quantities, Ricci curvature — and shows each fails on the Two-Radius problem: its radius is two, its Cheeger constant is one or grows with $k$, and its gradient norms barely fall with $n$.
- Section 2.2 tests the family empirically: with feature dimensions up to $1024$, GCN, GIN, GAT and GraphSAGE degrade as the number of sources grows to $200$ while a Set Transformer reaches $100\%$ accuracy on all instances and GAT reaches about $90\%$ only with a very low learning rate and long training; the source reads this as a case where disregarding the graph structure wins.

> [!notation]
> - $r$ — the radius of a transfer task, the distance from the source to the target; the source writes it `r`.
> - $G$ — the graph on which the task runs, as in [[Message-passing network with residual and aggregation weights]].
> - $h_G$ — the Cheeger constant of the graph, as in [[Cheeger constant]]; the source writes it `h_{G}`.

## Limits

The tasks are synthetic: the sources and targets carry one-hot identifiers and labels defined by the authors, and the conclusions concern those tasks, not benchmarks such as LRGB. The Ring Transfer task is not introduced by this paper, and neither is the Two-Radius family a variant of it: the paper introduces the Two-Radius and Generalized Two-Radius problems alongside it. The Two-Radius feature-dimension lower bound is stated for exact solution in $b$-bit floating-point arithmetic, so it bounds what an exactly-implemented MPNN must store, not what a trained network with finite precision attains, and the experiments that show MPNNs failing are small, with $n$ up to $200$ and best-of-several-runs accuracies. The paper does not state or resolve the conjecture of [[A topology-dependent distance threshold for message-passing networks]]; its ring-task result holds at every radius for a network whose feature dimension does not grow with it, and its bottleneck result concerns feature dimensions at fixed radius, not a distance threshold. It also does not prove that a transformer's success on these tasks generalizes to graph tasks with real structure, and the comparison with MPNN+VN rests on the synthetic family.
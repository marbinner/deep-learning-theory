---
type: paper
title: "On the Bottleneck of Graph Neural Networks and its Practical Implications"
authors: [Uri Alon, Eran Yahav]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2021)"
arxiv: "2006.05205"
summary: "Names over-squashing in graph neural networks: receptive fields grow exponentially with depth, so information from distant nodes is compressed into fixed-size vectors, and a fully-adjacent last layer relieves the bottleneck."
review: draft
---

## What it shows

- Attributes the failure of [[Graph neural networks|GNNs]] on tasks that need long-range interaction to a bottleneck in the aggregation of messages across a long path: the number of nodes in a node's receptive field grows exponentially with the number of layers, so an exponentially growing amount of information is squashed into fixed-length node vectors, crucial messages fail to reach their destinations, and the model learns only short-range signals ([[Oversquashing (definition)]]).
- Shows on a controlled synthetic problem (Tree-NeighborsMatch, a binary tree of depth equal to the problem radius, rooted at the target node) that [[Message-passing GNN|message-passing]] GNNs stop fitting the training data as the problem radius grows: GCN and GIN fit up to radius three and fail from radius four, with the training accuracy of GCN at radius four near seventy percent, while GAT fits one radius further, which the source attributes to GAT compressing only half of the leaves and expects of the architectures that do so, and hypothesises the same of GGNN's GRU cell ([[GNNs fail to fit long-range patterns beyond a small problem radius]]).
- Derives a combinatorial lower bound on the hidden size for fitting Tree-NeighborsMatch perfectly: the number of label assignments of the exponentially many leaves must fit in the number of distinguishable states of the node vector, so at a hidden size of thirty-two the radius is capped at seven for GCN and GIN, and one radius higher for the architectures that compress half of the leaves; empirically a hidden size of five hundred twelve fits radius seven at most.
- Shows that breaking the bottleneck by making the last layer fully adjacent (FA) improves extensively tuned models on four long-range benchmarks without retuning: the average error rate falls by forty-two percent on QM9, by twelve percent on ENZYMES and by 4.8 percent on NCI1, and VarMisuse reaches a new state of the art, while the improvement is not from increased reachability nor from larger hidden sizes ([[Breaking the graph bottleneck with a fully-adjacent layer improves long-range benchmarks]]).
- Separates over-squashing from under-reaching (a node cannot see beyond its number of layers) and from over-smoothing (node representations become indistinguishable): over-squashing can occur where the other two do not, as in the tree problem, and the two were demonstrated on different kinds of tasks.

## Limits

The paper has no theorem: the bottleneck is a hypothesis demonstrated on a controlled problem and on four benchmarks, and the lower bound on the hidden size is a counting argument over floating-point states, not a training guarantee — the source says the empirical minimum is higher than the combinatorial one because gradient descent is not guaranteed to find a storing solution. The synthetic problem is contrived: leaf labels are one-hot vectors concatenated with a count, and the source designed it to control the problem radius, and calls it contrived but resembling real-world problems. The QM9, ENZYMES, NCI1 and VarMisuse results measure one intervention (a fully-adjacent last layer) on models tuned by others, and the source itself says the FA layer is "a simple solution" whose purpose is to show the problem is prevalent, not to be the best fix. The separation from over-smoothing is a hypothesis, argued through a triangle in which over-smoothing may occur but there is no over-squashing and a tree in which over-squashing can occur but there is no reason for over-smoothing (Appendix E), and supported on QM9 only through the diameter argument, which separates over-squashing from under-reaching.
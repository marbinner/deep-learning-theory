---
type: definition
kind: property
summary: "What a graph neural network can distinguish: which pairs of graphs it maps to different embeddings."
about: "[[Expressivity of graph neural networks]]"
review: draft
---

The **expressive power** of a graph neural network, in the sense of [[xu2018how]], is the set of pairs of input graphs it maps to different embeddings: a network is more expressive than another when every pair it separates the other also separates. A network is *as powerful as* the [[Weisfeiler-Leman test]] when it separates exactly the pairs of graphs the test decides are non-isomorphic. The criterion is about distinguishability of the embeddings, not about training or generalization.

> [!notation]
> - $\mathcal{A}$ — a graph neural network, mapping graphs to embeddings.

## Remarks

The notion measures what the architecture can represent, leaving aside whether any choice of weights and any training run finds it: "a powerful heuristic called Weisfeiler-Lehman (WL) graph isomorphism test" is the yardstick, because the WL test separates graphs a broad class of them, with known exceptions such as regular graphs. The source measures power by separating non-isomorphic graphs, and states the upper bound for every aggregation-based network ([[Any aggregation-based GNN is no more powerful than the Weisfeiler-Lehman test]]) and the matching lower bound for networks with [[Injective aggregation and readout|injective aggregation and readout]] ([[With injective aggregation and readout a GNN reaches the power of the Weisfeiler-Lehman test]]).

A network can separate graphs without the separation being useful for a learning task; the source notes that a GNN meeting the criterion "generalizes the WL test by learning to embed the subtrees to low-dimensional space", which can help generalization when subtree co-occurrences are sparse. Expressive power in this sense says nothing about optimization or sample complexity.

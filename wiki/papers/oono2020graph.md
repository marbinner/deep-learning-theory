---
type: paper
title: "Graph Neural Networks Exponentially Lose Expressive Power for Node Classification"
authors: [Kenta Oono, Taiji Suzuki]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2020)"
arxiv: "1905.10947"
summary: "Proves that a GCN whose weights stay below a threshold set by the graph spectrum drives its output exponentially towards a subspace that carries only the connected components and the node degrees."
review: draft
---

## What it shows

- States a GCN without a readout as a dynamical system whose layer is the rectified linear unit applied to the symmetrically normalized adjacency times the features times the layer's weights, and proves that the distance of the output to an invariant subspace shrinks by a factor per layer that is the product of the largest singular value of the weights and a number from the graph spectrum ([[GCN output approaches a subspace of degrees and components exponentially]]).
- Specializes the bound to the GCN: when the graph has several connected components, the invariant subspace is spanned by the degree-weighted component indicators, so once the output is in it two nodes of the same component and the same degree carry identical features and cannot be told apart ([[GCN output approaches a subspace of degrees and components exponentially]]).
- Shows that on a sufficiently dense Erdős–Rényi graph, with the logarithm of the number of nodes over the expected degree going to zero, every GCN whose weights have maximum singular value below a threshold that grows with the graph satisfies the condition of the bound with probability at least one minus a chosen tolerance (the source's Theorem 3).
- Proposes a weight scaling that keeps the maximum singular value of each layer above the threshold given by the graph spectrum, and reports on Cora, CiteSeer and PubMed, with edges added to make the graphs denser, that GCNs whose weights stay below the threshold perform worse than those above it in almost all configurations (the source's Section 6.3).

## Limits

The bound is on the distance to the invariant subspace, not on accuracy: it says the output loses the information that distinguishes nodes of equal degree in a component, and the source interprets this as information loss for node classification. It assumes the rectified linear activation, because the proof uses the projection of the rectified linear unit onto the non-negative cone and the non-negativity of the eigenvector of the largest eigenvalue; the source says an extension to a sigmoid or a leaky rectified linear unit is not straightforward. It excludes the readout, so it does not apply directly to graph classification. The contraction needs the product of the weight scale and the spectral number to be below one, and the source notes that on the sparse citation networks it uses the threshold is about $1 + 3.6 \times 10^{-3}$, so the theorem covers only a narrow range of weights there and the experiments add edges to widen it. The source states that residual connections might not help on its own reasoning but cites a report that they do, and leaves their role open.
---
type: paper
title: "Weisfeiler and Leman Go Neural: Higher-Order Graph Neural Networks"
authors: [Christopher Morris, Martin Ritzert, Matthias Fey, William L. Hamilton, Jan Eric Lenssen, Gaurav Rattan, Martin Grohe]
year: 2019
venue: Proceedings of the AAAI Conference on Artificial Intelligence 33(01), 4602–4609
arxiv: "1810.02244"
doi: 10.1609/aaai.v33i01.33014602
summary: "Shows 1-dimensional GNNs have the same expressiveness as the 1-WL test, no more and with suitable weights exactly the same, and proposes k-GNNs based on the set-based k-WL."
review: draft
---

## What it shows

- Proves that for any labeled graph, every iteration of the 1-WL coloring refines (is finer than) the coloring induced by any 1-GNN of the message-passing form, for any initial encoding and any weights ([[The Weisfeiler-Lehman coloring refines any 1-GNN coloring]]).
- Proves that for every iteration there are weights and a 1-GNN architecture whose coloring is equivalent to the 1-WL coloring, so the two are equally powerful in distinguishing (sub-)graphs ([[A 1-GNN matches the power of the 1-WL test for suitable weights]]).
- Proposes $k$-GNNs, which pass messages between $k$-element node sets following the set-based $k$-WL, and proves the same two results for them at every order $k \geq 2$ ([[A k-GNN is no more powerful than the set-based k-WL]] and [[A k-GNN matches the power of the set-based k-WL for suitable weights]]).
- Reports an experimental study on graph classification and regression datasets in which the hierarchical $k$-GNNs confirm the theoretical findings ([[Higher-order information helps in graph classification and regression]]).

## Limits

The theorems concern the coloring of nodes (or $k$-sets) by distinguishability, not generalization; the paper says GNNs "may be viewed as an extension of the 1-WL which in principle have the same power but are more flexible" for adapting to the learning task. The characterization of the power of 1-WL that the authors transfer to 1-GNNs is the one known for the algorithm, and both share its shortcomings (e.g. triangle counts, the union of a triangle and a 4-cycle). The $k$-GNN results are for the set-based variant of $k$-WL, which the paper notes differs slightly from the folklore variant.

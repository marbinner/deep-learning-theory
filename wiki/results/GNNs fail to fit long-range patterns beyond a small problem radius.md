---
type: result
summary: On a synthetic tree problem whose radius is the tree depth, GCN and GIN stop fitting the training data from radius four and all four GNN types from radius five, while GAT and GGNN fit one radius further.
rigor: empirical
provenance: published
source: "[[alon2021bottleneck]]"
locator: "Section 4.1"
assumes: ["[[Message-passing GNN]]"]
shows: ["[[Oversquashing (definition)]]"]
unreported: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

On Tree-NeighborsMatch, the synthetic problem of [[alon2021bottleneck]] in which the target node is the root of a binary tree of depth $r$ whose leaves carry the labels to match, [[Message-passing GNN|message-passing]] GNNs of [[Graph neural networks]] fail to fit the training data as the problem radius $r$ grows: GCN and GIN fit perfectly up to $r = 3$ and suffer [[Oversquashing (definition)|over-squashing]] from $r = 4$, and at $r = 5$ all four GNN types tested fail to fit the data perfectly. GAT reaches perfect accuracy at $r = 4$, one radius further than GCN and GIN, which aggregate all neighbors before combining them with the node's own representation; the source attributes the difference to GAT weighting the incoming messages by the target's own representation, so that at the last layer it absorbs only the relevant incoming edge and compresses only half of the leaves into one vector, and expects the architectures that compress only half of the information to succeed at a radius larger by one. For GGNN the source offers only a hypothesis, following Levy et al. (2018), that its GRU cell filters incoming edges as GAT does but as element-wise attention.

```quote
In contrast, in tasks that also depend on long-range information (and thus have larger problem radii), we hypothesize that the explanation for limited performance is over-squashing.
```

## Method

The source reports this in its Section 4.1 and Figure 3. Each dataset is one tree depth $r$ (the problem radius), with up to $32{,}000$ examples; the target node is initialized with a learned vector concatenated with a one-hot vector of its number of blue neighbors, the leaves with their one-hot label concatenated with their count, and the intermediate nodes with another learned vector. The network is an initial linear layer, then $r + 1$ graph layers, then a linear layer and a softmax; the graph layers are GCN, GGNN, GIN and GAT, each with residual connections and layer normalization, hidden dimension $32$, Adam with learning rate $10^{-3}$ decayed by $0.5$ after $1000$ epochs without improvement, and training stopped after $2000$ epochs without improvement, which usually meant tens of thousands of epochs. The source varied activations, normalizations, batch sizes and weight unrolling and reports the best configuration of each. A control at depths $4$ to $8$ in which the leaves stay two hops from the branching root while the target sits at the far end of a chain of length up to $6$, so the leaves remain far from the target, keeps the long range but removes the growing compression, and every GNN type then fits the data to close to $100\%$ at every distance.

## Remarks

The finding is an observation on this synthetic problem at these sizes, not a theorem: it says the models as trained failed to fit, which the source reads as over-squashing because the control removes the compression and the fit returns. The problem is contrived by design — the leaf labels are counts, not features from a real graph — and the source says it designed the problem to control the problem radius, and calls it contrived but resembling real-world problems. The counting bound of Section 5 of the same paper puts a ceiling on the radius a given hidden size can fit, proved for GCN and GIN: at a hidden size of $32$ no GCN or GIN can reach perfect accuracy beyond $r = 7$, and for the architectures that compress only half of the leaves the source puts the ceiling one radius higher; empirically a hidden size of $512$ fits $r = 7$ at most. The result names the data and the target of the synthetic problem, which the source does not state as a condition of anything else, so they are listed as unreported rather than assumed.
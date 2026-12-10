---
type: result
summary: Any message-passing GNN that maps two non-isomorphic graphs to different embeddings is also separated by the Weisfeiler-Lehman test, so the test bounds the discriminative power of every such GNN.
rigor: proved
kind: lemma
provenance: published
source: "[[xu2018how]]"
locator: "Lemma 2"
assumes: ["[[Message-passing GNN]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $G_1$ and $G_2$ be any two non-isomorphic graphs. If a [[Message-passing GNN|message-passing GNN]] $\mathcal{A}$ maps them to different embeddings, then the [[Weisfeiler-Leman test]] also decides that $G_1$ and $G_2$ are not isomorphic. So for every pair of graphs a message-passing GNN separates, the test separates too: the test's power is an upper bound on the GNN's.

> [!notation]
> - $\mathcal{A}$ — the GNN, mapping graphs to embeddings.

```quote
Let $G_{1}$ and $G_{2}$ be any two non-isomorphic graphs. If a graph neural network $\mathcal{A}:\mathcal{G}\rightarrow\mathbb{R}^{d}$ maps $G_{1}$ and $G_{2}$ to different embeddings, the Weisfeiler-Lehman graph isomorphism test also decides $G_{1}$ and $G_{2}$ are not isomorphic.
```

## Proof

The source proves it in its Appendix A, by induction on the layers. If the test cannot tell the two graphs apart, then at every iteration the two graphs have the same multiset of node labels, and the induction shows that equal WL labels force equal GNN features at every layer, for any choice of aggregation and update. The final node-feature multisets of the two graphs then coincide, and the readout, being permutation invariant, gives the same embedding — contradicting that $\mathcal{A}$ separates them.

## Remarks

The lemma holds for every choice of the aggregation and update functions and every weight initialization, which is why the parts of the setup they touch are listed as independent of. It says nothing about what a GNN can learn to do with its power, nor about graphs the test itself cannot separate: pairs such as regular graphs are beyond both it and every message-passing GNN. The statement covers exactly the [[Message-passing GNN|message-passing]] class; architectures outside it are not bounded by it.

---
type: result
summary: With injective aggregation, injective update and an injective readout, a message-passing GNN with enough layers separates every pair of graphs the Weisfeiler-Lehman test separates.
rigor: proved
kind: theorem
provenance: published
source: "[[xu2018how]]"
locator: "Theorem 3"
assumes: ["[[Message-passing GNN]]", "[[Countable input features]]", "[[Injective aggregation and readout]]"]
independent-of: [target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $\mathcal{A}$ be a [[Message-passing GNN|message-passing GNN]] whose input features come from a countable set ([[Countable input features]]) and which satisfies [[Injective aggregation and readout]]: its layer update is $h_v^{(l)} = \psi(h_v^{(l-1)}, g(\{h_u^{(l-1)} : u \in \mathcal{N}_G(v)\}))$ with $g$ and $\psi$ injective, and its graph-level readout is injective. Then with a sufficient number of layers, $\mathcal{A}$ maps every pair of graphs that the [[Weisfeiler-Leman test]] decides are non-isomorphic to different embeddings. Together with [[Any aggregation-based GNN is no more powerful than the Weisfeiler-Lehman test]], this says such a GNN separates exactly the pairs the test separates.

> [!notation]
> - $\mathcal{A}$ — the GNN, mapping graphs to embeddings.

```quote
Let $\mathcal{A}:\mathcal{G}\rightarrow\mathbb{R}^{d}$ be a GNN. With a sufficient number of GNN layers, $\mathcal{A}$ maps any graphs $G_{1}$ and $G_{2}$ that the Weisfeiler-Lehman test of isomorphism decides as non-isomorphic, to different embeddings if the following conditions hold: [...] $\mathcal{A}$ aggregates and updates node features iteratively with $h_{v}^{(k)}=\phi\left(h_{v}^{(k-1)},f\left(\left\{h_{u}^{(k-1)}:u\in\mathcal{N}(v)\right\}\right)\right),$ where the functions $f$, which operates on multisets, and $\phi$ are injective. [...] $\mathcal{A}$'s graph-level readout, which operates on the multiset of node features $\left\{h_{v}^{(k)}\right\}$, is injective.
```

## Proof

The source proves it in its Appendix B, by induction on the layers. At every layer there is an injective map from the WL labels to the GNN features: the composition of the injective aggregation and update with the WL hash is injective, so distinct WL labels stay distinct in the features. At the iteration where the test separates the two graphs, their multisets of node labels differ, so the multisets of features differ, and the injective readout maps them to different embeddings.

## Remarks

"A sufficient number of layers" is not made quantitative: the number depends on the graphs, and the source does not bound it. The theorem assumes [[Countable input features]]; for continuous node features the source writes that "uncountable sets [...] need some further considerations" and leaves them to future work. The countability assumption is on the input features only: the source shows that the features of a fixed model stay in a countable range at every layer (its Lemma 4). Like the upper bound, this is a statement about what the architecture can represent, not about training or generalization.

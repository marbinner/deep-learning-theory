---
type: result
summary: In the source's language models, deep equilibrium models reduced training memory by over 80% and up to 88% relative to layer-based networks of similar size.
rigor: empirical
provenance: published
source: "[[bai2019deep]]"
locator: "Section 5.2, Tables 2 and 3"
about: ["[[Deep equilibrium models]]"]
assumes: ["[[Deep equilibrium model]]", "[[Broyden's method for a fixed point]]", "[[WikiText-103]]", "[[Penn Treebank]]", "[[Autoregressive next-token objective]]"]
review: draft
---

In the word-level language models of [[bai2019deep]] on [[WikiText-103]] and the [[Penn Treebank]], a [[Deep equilibrium model]] trained with [[Broyden's method for a fixed point]] used over 80% less training memory than a layer-based network of similar size, and up to 88% less. The comparison excludes word embeddings.

```quote
For conventional deep networks with $L$ layers, the training memory complexity is $O(L)$ since all intermediate activations are stored for backpropagation. In comparison, DEQs have an $O(1)$ (i.e., constant) memory footprint due to the root-finding formulation. We benchmark the reduced memory consumption in the last column of Tables 2 and 3, with controlled sequence lengths and batch sizes for fairness. On both instantiations, the DEQ approach leads to an over 80% (up to 88%) reduction in memory consumption by the model (excluding word embeddings, which are orthogonal to the comparison here).
```

## Method

The source compares a DEQ-TrellisNet with a 60-layer TrellisNet on Penn Treebank (Table 2), and on WikiText-103 a DEQ-TrellisNet with a 70-layer TrellisNet and a DEQ-Transformer with Transformer-XL (Table 3), at similar parameter counts. The memory footprint is benchmarked with input sequence length 150 and batch size 15, excluding word embeddings, and the DEQ solves its fixed point with Broyden's method. The parameters of the equilibrium layer are initialized from $\mathcal{N}(0, 0.05)$ (Section 5, "Initialization of DEQ"). The source reports a single benchmark per model pair, not a distribution over runs.

## Remarks

- The paper reports the memory reduction for its own implementations and model sizes; it does not give a formula for the memory of a DEQ as a function of depth, because the model has no fixed depth.
- The result is an observation on two language corpora and two layer families. It does not say that every DEQ uses less memory than every layer-based network, and the comparison excludes embeddings.

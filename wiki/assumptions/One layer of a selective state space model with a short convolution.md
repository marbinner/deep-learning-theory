---
type: assumption
summary: The sequence model is one layer of a selective state space model whose tokens first pass a short convolution, so that each token carries a pair of neighbouring tokens into the layer.
axis: architecture
source: "[[huang2025input]]"
locator: "Section 5.1"
about: ["[[Memory for selective recall]]"]
review: draft
---

The sequence model is a single layer of a [[Selective state space model|selective state space model]], and the tokens reach it through a convolution of width two, so that the quantity the layer multiplies the previous state by and the quantity it adds to it are each a function of two consecutive tokens. The convolution is the short convolution of the Mamba block; the source's constructions use it to read the pairs of tokens that carry the associations.

```quote
A size-$2$ (nonlinear) convolution kernel combines token pairs, extracting key-value pairs and removing non-informative ones (e.g., value-key, value-value).
```

## Remarks

- The condition is on the width of the convolution and on the number of layers, not on what the state space layer computes: it holds for the S6 layer of Mamba and for the layer of Mamba-2, and also for the S4D layer that the source's Theorem 4 puts the convolution in front of. A Mamba block is the short convolution, the layer and a gate branch; this condition says nothing of the gate branch, and the block the source's Theorem 4 builds on carries one.
- With three independent convolutions of one Mamba-2 layer the same task is solved on a smaller model (Theorem 3 of [[huang2025input]]), so the condition is not the reason for the size of the construction but a common feature of the three.
- The source does not state the condition as an assumption; this note collects what the three constructions in Section 5.1 have in common, which is one layer with a short convolution in front of the state space layer.
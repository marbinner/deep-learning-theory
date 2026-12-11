---
type: definition
kind: property
summary: The key-value memory property of a feed-forward layer is that its keys match interpretable patterns in the input and its values give the distribution of the token that follows such a pattern.
source: "[[geva2021transformer]]"
locator: "Section 2"
review: draft
---

**Key-value memory in feed-forward layers** is the property of a transformer feed-forward layer, read as a [[transformer feed-forward layer as a key-value memory]], that each key $\kappa_i$ matches a pattern in the input sequence and each value $\nu_i$ gives a distribution over the token that follows that pattern. The property is about what the learned keys and values mean, not only about the algebraic form of the layer, and it is strongest in the upper layers.

```quote
We conjecture that each key vector $\mathbf{k}_{i}$ captures a particular pattern (or set of patterns) in the input sequence (Section 3), and that its corresponding value vector $\mathbf{v}_{i}$ represents the distribution of tokens that follows said pattern (Section 4).
```

## Remarks

The source calls this a conjecture and tests it by retrieving the training prefixes that most strongly activate each key, having experts label the patterns, and projecting each value onto the output vocabulary. It finds the property in one 16-layer language model trained on WikiText-103; it does not claim that every unit has a single human-readable pattern.

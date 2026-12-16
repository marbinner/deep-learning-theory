---
type: result
summary: "A one-layer Mamba model without gating solves multi-query associative recall exactly with an embedding and a state that grow linearly in the number of key-value pairs, up to a logarithmic factor in the vocabulary."
rigor: proved
kind: theorem
provenance: published
source: "[[huang2025input]]"
locator: "Theorem 2"
assumes: ["[[A one-layer Mamba block without gating]]", "[[Multi-query associative recall task]]"]
independent-of: [data, initialization, objective, algorithm, regime]
about: ["[[Memory for selective recall]]"]
review: draft
---

There is a [[Mamba]] model of the kind in [[A one-layer Mamba block without gating|one layer without gating]] that solves the [[Multi-query associative recall task|multi-query associative recall task]] with $\kappa$ pairs exactly, on an embedding whose size grows as $\kappa$ plus the logarithm of the size of the vocabulary, and on a state of size $\kappa$: one column of the state per pair, holding the value paired with that pair's key, and the query read out of the column of its own key.

```quote
There exists a $1$-layer Mamba model without gating that solves MQAR with $\kappa$ pairs using embedding size $d=O(\kappa+\log|V|)$, and state size $N=\kappa$.
```

> [!notation]
> - $\kappa$ — the number of key-value pairs that a stream holds, and so the number of associations that must be recalled at once.

## Proof

In the source, Section 5.1 with the details in Appendix C. The construction first writes each pair into its own state coordinate with standard basis embeddings of the keys and the values, and then applies the Johnson–Lindenstrauss lemma to bring the embedding down from the sum of the two alphabet sizes to that of $\kappa$ plus the logarithm of the vocabulary size.

## Remarks

- The result is an existence statement about a construction. The paper says its analysis "does not consider the aspects of optimization and generalization" (Section 6), and does not claim that training finds the weights.
- The bound is on the state of one layer and on its embedding, not on the number of parameters of a model, and it counts the state as $\kappa$ real coordinates: it says nothing about how many bits each coordinate carries.
- The same task is solved by a Mamba-2 layer on an embedding and a state that grow only logarithmically in $\kappa$ (Theorem 3 of [[huang2025input]]), and by a Mamba layer with an S4D mixer on a larger embedding and a state of size one (Theorem 4 of that paper), so the size of the construction depends on the mixer and not on selectivity alone.
- The source reports that the size the construction asks for separates the trained models that reach exact accuracy from those that do not, on a grid of the number of pairs and of the embedding dimension, with the state size fixed per architecture — $N = 2\kappa$ for Mamba, $N = 8\log\kappa$ for Mamba-2, the logarithm in the base $e$, as the source's figure writes it, and $N = 4$ for S4D — at a sequence length of 100 and a vocabulary of 128 (Section 5.1, Figure 2). That figure sweeps the embedding dimension and not the state size; the sweep over the state size is in Appendix D.3, Figure A.3. Both are experiments on synthetic data at small sizes, and neither is a theorem about training.
- The state grows with the number of pairs and not with the length of the sequence, which is what the gated-convolution constructions of [[arora2023zoology]] cannot do; see [[A gated convolution with data-independent filters solves multi-query associative recall in polylogarithmic layers]].
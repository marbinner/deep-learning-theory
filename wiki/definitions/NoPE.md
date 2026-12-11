---
type: definition
kind: object
family: positional-encoding
summary: "NoPE is a decoder-only transformer with no positional encoding: no position vector is added to its input and no position-dependent term enters its attention layers."
axis: architecture
source: "[[kazemnejad2023impact]]"
locator: "Section 3, Architecture"
scheme: none
learned: false
applied-to:
review: draft
---

A **NoPE** transformer (from *no positional encoding*) is a decoder-only transformer that is given no positional encoding: no position vector is added to the token embeddings, and no position-dependent bias, rotation or relative term is added inside the attention layers. The source obtains it by removing the positional encoding from the same decoder-only architecture and using the same hyperparameters as the four explicit encodings it compares with, training every model from scratch on each task (Section 3). It notes that decoder-only Transformers with a causal attention mask are not permutation invariant and can model sequences even without explicit position information (Section 2).

```quote
We use a conventional decoder-only Transformer architecture as a base for all experiments and consider different approaches for encoding positions: Absolute Position Embedding (APE), ALiBi, Rotary and T5’s Relative Bias. We also consider removing the positional encoding (NoPE) to better understand its role in length generalization.
```

## Remarks

- The name is the source's abbreviation for *no positional encoding*. The same choice was studied earlier, as *NoPos*, by [[haviv2022transformer]], who report that causal language models trained without any explicit positional encoding approach the validation perplexity of models trained with learned, sinusoidal or ALiBi encodings on WikiText-103 and the Pile, though they note that NoPos is slightly worse in every comparison (Sections 4 and 9).
- The source shows that a NoPE model can recover absolute positions in its first layer and, if that information is not overwritten by later layers, implement a relative encoding on top of it, as constructions of weights (Theorems 1 and 2), and that after training its attention patterns are closest to those of T5's relative bias (Section 5).

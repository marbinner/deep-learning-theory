---
type: definition
kind: procedure
summary: Deterministic decoding that chooses, at each position, the token with the highest conditional probability the language model assigns.
axis: algorithm
source: "[[welleck2020neural]]"
locator: "Section 3, Deterministic Decoding"
implies: ["[[Maximization-based decoding]]"]
review: draft
---

**Greedy decoding** is the deterministic decoding procedure that selects, at each position, the token with the highest conditional probability the language model assigns given the tokens before it. It is a special case of [[Maximization-based decoding]].

```quote
Two widely used deterministic decoding approaches are greedy search and beam search. The former can be seen as a special case of the latter. Greedy search selects the highest probability token at each time step: $x_{t}=\arg\max p_{\theta}(x_{t}|x_{<t})$. Beam search maintains a fixed-size set of partially-decoded sequences, called hypotheses. At each time step, beam search forms new hypotheses by appending each token in the vocabulary to each existing hypothesis, scoring the resulting sequences
```

## Remarks

The source notes that greedy search is a special case of beam search and that both depend highly on the model's underlying probabilities (Section 3).

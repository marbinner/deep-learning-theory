---
type: definition
kind: object
summary: "A dictionary of tokens together with an encoding and a decoding that map strings of characters to sequences of tokens and back, used to define the likelihood models trained on tokenized data."
axis: [data]
source: "[[rajaraman2024analysis]]"
locator: "Section 2"
review: draft
---

Fix an alphabet $\mathcal{A}$ of characters. A **tokenizer** is a tuple $\mathcal{T} = (\mathcal{W}, \mathrm{DS}, \textsf{enc}(\cdot), \textsf{dec}(\cdot))$, where $\mathcal{W}$ is a dictionary of tokens, $\mathrm{DS}$ stores additional information about the tokens — in BPE, that every token is constructed from a pair of shorter tokens — $\textsf{enc}(\cdot)$ maps strings of characters to sequences of tokens, and $\textsf{dec}(\cdot)$ maps sequences of tokens back to strings of characters. The tokenizer is **consistent**: $\textsf{dec}(\textsf{enc}(\cdot))$ is the identity. A likelihood model trained on the tokenized data has the form $Q \circ \textsf{enc}(\cdot)$, with $Q$ a joint distribution over sequences of tokens, and its cross-entropy loss on a fresh sequence is the negative log-likelihood of the encoded sequence.

```quote
A tokenizer is a tuple $\mathcal{T}=(\textsf{Dict},\textsf{DS},\textsf{enc}(\cdot),\textsf{dec}(\cdot))$. Here Dict is a collection of tokens and DS is a data-structure which stores additional information about tokens; for instance, in BPE, every token is constructed from a pair of shorter tokens, and this additional information is stored in DS. If not explicitly instantiated, $\textsf{DS}=\emptyset$. The encoding function $\textsf{enc}(\cdot)\mathrel{\mathop{\mathchar 58\relax}}\mathcal{A}^{\star}\to\textsf{Dict}^{\star}$, which is implicitly a function of DS, maps strings of characters to a sequence of tokens, and likewise, the decoding function $\textsf{dec}(\cdot)\mathrel{\mathop{\mathchar 58\relax}}\textsf{Dict}^{\star}\to\mathcal{A}^{\star}$ maps a sequence of tokens to a string of characters. We assume that the tokenizer is “consistent”, namely, $\textsf{dec}(\textsf{enc}(\cdot))$ is the identity function.
```

> [!notation]
> - $\mathcal{T}$ — the tokenizer: the tuple the definition defines.
> - $\mathcal{A}$ — the finite alphabet of characters the tokenizer encodes; the source writes it the same way.
> - $\mathcal{W}$ — the dictionary of tokens of the tokenizer; the source writes it `Dict`. The wiki writes the data distribution $\mathcal{D}$, so the dictionary takes this letter.
> - $\mathrm{DS}$ — the data structure that stores the construction rules of the tokens; empty when the tokenizer has none.
> - $\textsf{enc}(\cdot), \textsf{dec}(\cdot)$ — the encoding and decoding functions of the tokenizer, mutually inverse.
> - $Q$ — a likelihood model: a joint distribution over sequences of tokens.

## Remarks

- The source writes the dictionary `Dict` and the data structure `DS`; this note writes them upright, $\mathcal{W}$ and $\mathrm{DS}$, because the wiki's registry gives $\mathcal{D}$ to the data distribution.
- The definition is a condition on the data pipeline only: it says nothing about how the dictionary is learnt, which is what the tokenization algorithms of [[zouhar2023formal]] (BPE) and [[rajaraman2024analysis]] (the LZW tokenizer) do.
- Jointly optimizing the tokenizer and the likelihood model is a chicken-and-egg problem, as the source notes: optimizing the tokenizer requires the optimal likelihood model over its tokens, and learning that model requires a committed tokenizer (Section 2).
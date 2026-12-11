---
type: assumption
summary: The model is trained to predict the next token of a sequence given the tokens that precede it.
axis: target
source: "[[tian2023scan]]"
locator: "Section 3, Problem Setting"
review: draft
---

The target is the next token of the sequence: given the tokens that precede it, the model predicts the token that follows.

```quote
We call $x_{T}=m$ as the query token of the sequence, and $x_{T+1}=n$ as the next token to be predicted. Other tokens $x_{t}$ ($1\leq t\leq T-1$) that are encoded in $X$ are called contextual tokens.
```

## Remarks

- The assumption is about the target, not about the data: the corpus, its vocabulary and its size are separate conditions.
- The note is used for the experiments of [[tian2023scan]] on WikiText, which predict the next token of the corpus; the theorems of the same paper are stated for the synthetic [[sequence-class data model]].
---
type: assumption
summary: The input sequence is taken to be long, so that the number of occurrences of a context token in a sequence approaches its conditional probability.
axis: regime
source: "[[tian2023scan]]"
locator: "Assumption 1"
review: draft
---

The input sequence is long: its length $T$ is taken to infinity. Then the number of occurrences of a context token in a sequence, divided by the sequence length, approaches the conditional probability that the token appears given the next token to be predicted, so that the attention over the context positions depends on the sequence class and not on the particular draw of the sequence.

```quote
We consider (a) no positional encoding, (b) The input sequence is long ($T\rightarrow+\infty$) and (c) The decoder layer learns much faster than the self-attention layer (i.e., $\eta_{Y}\gg\eta_{Z}$). [...] Assumption (b) indicates that the frequency of a token $l$ in the sequence approaches its conditional probability $\mathbb{P}(l|m,n):=\mathbb{P}(l|x_{T}=m,x_{T+1}=n)$.
```

> [!notation]
> - $T$ — the length of the sequence: its number of tokens.

## Remarks

- With a long sequence every context token of a class appears in proportion to its probability, so the per-token attention weight that a query gives a token is its conditional probability times a factor from its logit, up to the normalisation (the source's Equation 5).
- The assumption is about the analysis; the experiments use sequences of length 128 and 256, which the source does not claim are long enough for the limit to be exact.
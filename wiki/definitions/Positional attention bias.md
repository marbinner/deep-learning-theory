---
type: definition
kind: property
summary: The part of the attention that a model gives to a passage in its input which depends on where the passage stands, and not on what it contains.
source: "[[hsieh2024found]]"
locator: "Section 3.1, Eq. (1)"
review: draft
---

**Positional attention bias** is the part of the attention that a model gives to a passage in its input context which depends only on the position of the passage, and not on its content or on its relevance to the query. In the model of [[hsieh2024found]], the attention given to the document at position $k$ of the input context is written as

$$\operatorname{Attn}_k = g\left(\operatorname{rel}_k, \operatorname{bias}(k)\right),$$

where $\operatorname{rel}_k$ is the relevance of the document to the query, $\operatorname{bias}(k)$ is its positional attention bias, and $g$ increases in both arguments. The bias is then what is left of the attention that a document receives once its relevance is taken out. The paper removes it rather than estimating it: the attention on a document minus the attention on a fixed dummy document at the same position is what it calls the calibrated attention, an estimate of the relevance of the document up to the constant relevance of the dummy.

```quote
We thus consider modeling the observable attention weights allocated to the $k$-th document of an input $x^{\mathrm{prompt}}$ as: [...] where $\mathrm{rel(\cdot)}$ measures the relevance of an input document, $\mathrm{bias}(\cdot)$ characterizes the positional attention bias, and $f(\cdot)$ is some unknown monotonically increasing function w.r.t. to both $\mathrm{rel}(x^{\mathrm{doc}}_{k})$ and $\mathrm{bias}(k)$.
```

> [!notation]
> - $\operatorname{Attn}_k$ — the attention that the model gives to the document at position $k$, averaged over its tokens.
> - $\operatorname{rel}_k$ — the relevance of the document at position $k$ to the query.
> - $\operatorname{bias}(k)$ — the positional attention bias at position $k$.
> - $g$ — the function that combines the relevance and the position of a document into its attention.

## Remarks

The definition is a model of the attention, not a measured quantity: [[hsieh2024found]] fit it to the attention of one model and report that the two conditions it implies hold for 83% and 72% of sampled document pairs. The paper writes the attention as a function of a prompt and an index, `Attn(x^{prompt}, k)`, and overloads it for the attention given to a document at a position; this note writes the latter. The source's symbol `x^{doc}` is the document, and `K` is the number of documents in the context.

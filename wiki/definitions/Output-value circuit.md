---
type: definition
kind: object
uses: ["[[Residual stream]]"]
summary: The matrix that says how attending to one token changes the logits of every output token for one head, the token-to-token form of its output and value projections.
source: "[[elhage2021mathematical]]"
locator: "Splitting Attention Head terms into Query-Key and Output-Value Circuits"
architectures: ["[[Transformers]]"]
review: draft
---

Let $h$ be an attention head and let $N^h$ be the product of its output projection with its value projection. The **output-value circuit** of $h$ is the matrix $\mathcal{U} N^h \mathcal{E}$. Its entry for a source token and an output token says how much attending to that source token changes the logit of that output token: the value projection reads a subspace of the source token's residual stream, the output projection writes it back, and the unembedding turns the written vector into logits.

```quote
W_UW_{OV}^hW_E — We call this matrix the “Output-Value (OV) circuit.” It describes how a given token will affect the output logits if attended to. [...] The QK circuit is formed by tracing the computation of a query and key vector up to their attention head, where they dot product to create a bilinear form. The OV circuit is created by tracing the path computing a value vector and continuing it through up to the logits.
```

> [!notation]
> - $N^h$ — the output-value weight matrix of head $h$: the product of its output projection with its value projection, a $d_{\mathrm{model}}\times d_{\mathrm{model}}$ matrix of rank at most $d_{\mathrm{head}}$.
> - $\mathcal{U}$ — the unembedding matrix: it maps a vector of the residual stream to logits over the vocabulary.

## Remarks

- The circuit is linear in the source token's embedding: once the attention pattern is fixed, the whole contribution of the head to the logits is the pattern applied to this matrix. That is what makes a one-layer model a collection of token-to-token maps.
- The source writes the combined matrix as `W_{OV}^h = W_O^hW_V^h` and the circuit as `W_UW_{OV}^hW_E`. This note writes $N^h$, $\mathcal{U}$ and $\mathcal{E}$; the value and output projections always operate together, so the circuit, and not either projection, is the object with the meaning.
---
type: definition
kind: object
uses: ["[[Residual stream]]"]
summary: The matrix that gives the attention score of every pair of tokens for one head, the token-to-token form of the head's query and key projections.
source: "[[elhage2021mathematical]]"
locator: "Splitting Attention Head terms into Query-Key and Output-Value Circuits"
architectures: ["[[Transformers]]"]
review: draft
---

Let $h$ be an attention head and let $M^h$ be the product of its query projection with its key projection. The **query-key circuit** of a head in the first layer is the matrix

$$C^h_{\mathrm{QK}} = \mathcal{E}^\top M^h \mathcal{E},$$

where $\mathcal{E}$ is the token embedding matrix. Its row is a query token, its column is a key token, and each entry is the attention score that the query gives the key before the softmax. For a head in a later layer the same bilinear form is applied to the residual stream the head reads: the entry for a query at position $s$ and a key at position $r$ is $\varrho_s^{(l-1)\top} M^h \varrho_r^{(l-1)}$.

```quote
The key thing to notice is that these terms consist of two separable operations, which are at their heart two [n_\text{vocab},~ n_\text{vocab}] matrices: [...] W_E^T W_{QK}^h W_E — We call this matrix the "query-key (QK) circuit." It provides the attention score for every query and key token. That is, each entry describes how much a given query token "wants" to attend to a given key token.
```

> [!notation]
> - $M^h$ — the query-key weight matrix of head $h$: the product of its query projection with its key projection, a $d_{\mathrm{model}}\times d_{\mathrm{model}}$ matrix of rank at most $d_{\mathrm{head}}$.
> - $d_{\mathrm{head}}$ — the dimension of the query, key and value vectors of a head.
> - $C$ — the query-key circuit: the matrix of attention scores over pairs of token positions, for one head.
> - $s$, $r$ — indices of token positions, the query and the key.

## Remarks

- The queries and keys themselves are intermediate. The source notes that the two projections always operate together, so that keys and queries can be reparameterized without changing the head; the circuit is the object with the meaning.
- The source writes the combined matrix as `W_{QK}^h = W_Q^{hT}W_K^h` and the first-layer circuit as `W_E^T W_{QK}^h W_E`. This note writes the combined matrix $M^h$, the embedding matrix $\mathcal{E}$ and the residual stream $\varrho^{(l)}$, so that the definition covers every layer; the translation is only of names.
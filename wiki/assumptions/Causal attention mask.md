---
type: assumption
summary: The attention of every token reads only the keys of the tokens at its own position and earlier, so no token's representation depends on a later token.
axis: architecture
source: "[[vaswani2017attention]]"
locator: "Section 3.2.3 (Masked multi-head self-attention)"
review: draft
---

The attention of every token reads only the keys of the tokens at its own position and earlier, so the representation of a token at layer $\ell$ depends only on the tokens at positions $1$ through its own. In the [[Scaled dot-product attention|scaled dot-product attention]] of a [[Transformers|transformer]] this is written as setting every entry of the attention matrix above the diagonal to $-\infty$ before the softmax, so the attention weight on a later key is exactly $0$; a decoder-only language model is a transformer with this mask on every layer.

```quote
We need to prevent leftward information flow in the decoder to preserve the auto-regressive property. We implement this inside of scaled dot-product attention by masking out (setting to $-\infty$) all values in the input of the softmax which correspond to illegal connections.
```

## Remarks

- The mask is what makes the sink's location possible: the initial tokens are the tokens almost every later token can see under the causal mask, and so are the ones most readily trained to serve as sinks ([[xiao2024efficient]]'s visibility argument), and the over-squashing bound of [[Sink attention bounds the sensitivity of one token to another]] runs over causal paths only.
- Encoder–decoder transformers mask the decoder's attention against future decoder positions and read the encoder without a mask; the condition here is the one a decoder-only model has.
- Bidirectional attention fails the condition. The source of the sink measurement in [[xiao2024efficient]] finds the sink on the `[SEP]` token in BERT-base-uncased (Appendix H) and does not say why it sits there.

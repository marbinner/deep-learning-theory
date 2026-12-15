---
type: assumption
summary: "The model is standard softmax attention with a single query token presented alongside the input, its heads' outputs summed, with unrestricted value dimension and bit precision, read by linear or polynomial-threshold predictors."
axis: architecture
source: "[[hsuxu2026attention]]"
locator: "Section 2, Attention and Linear classifiers"
review: draft
---

The model is the standard softmax attention mechanism with only a single query vector, which stands for a special `[CLS]` token presented alongside the input tokens; each head computes the softmax-weighted sum of the values of the input tokens, and a $J$-head attention layer is the sum of the outputs of its $J$ heads, all with the same value vector dimension. The dimension of the query and key vectors is irrelevant because the query appears only through an inner product with the keys. The dimension and the bit precision level of the value vectors are unrestricted. The layer is read either by unambiguous linear classifiers (the min/max scenario) or by a polynomial threshold function of degree $D$ (the Boolean scenario).

```quote
We consider the standard softmax attention mechanism with only a single query vector $q$, which can be regarded as corresponding to a special [CLS] token (per the convention from BERT [6]) presented alongside the actual input $(x_{1},\dotsc,x_{n})$. [...] An $H$-head attention layer is a collection of $H$ attention heads (with the same value vector dimension $d$) that computes the sum of outputs of all $H$ attention heads on a given input.
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `H`, which this wiki gives to the Hessian.
> - $D$ — the degree of the polynomial threshold readout; the source writes it `D`.
> - $v_d$ — the dimension of the value vectors; the source writes it `d`, which this wiki gives to the input dimension.
> - $\tau$ — the threshold degree of the Boolean function being computed; the source writes it `T`, which this wiki gives to the number of loops of a looped transformer.

## Remarks

- The condition restricts the architecture and the read-out together: the lower bounds of [[hsuxu2026attention]] are against linear classifiers or polynomial threshold functions after the layer, not against arbitrary predictors; the paper's Appendix D extends part of the first bound to Lipschitz families.
- The single query token and the absence of positional embeddings and layer normalization are part of the condition; the paper names the joint role of multiple heads and layers as future work.
- Unrestricted dimension and precision are part of the condition: the bound $D\times J\geq \tau$ of Theorem 2 of [[hsuxu2026attention]], where $\tau$ is the threshold degree of the function computed, holds with both unbounded, so heads cannot be traded for either analog resource, as in [[rajaraman2026head]].

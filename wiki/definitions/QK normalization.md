---
type: definition
kind: object
family: normalization
summary: "QK normalization: the queries and the keys of an attention head are each normalized with layer normalization before their dot product forms the attention logits, which prevents the divergence from uncontrolled attention logit growth."
axis: architecture
source: "[[dehghani2023scaling]]"
locator: "Section 2, \"QK Normalization\"; Appendix B"
normalizes-over: features
centres: false
learned-scale: true
learned-shift: false
batch-statistics: false
review: draft
---

**QK normalization** is the normalization of the queries and the keys of one attention head, applied before their product forms the attention logits. With $U$ the token vectors of the head, $G^{\mathrm{q}}$ and $G^{\mathrm{k}}$ its query and key weight matrices, and $\operatorname{LN}$ the layer normalization of [[Layer normalization (definition)]], the attention of [[Scaled dot-product attention]] becomes

$$\operatorname{softmax}\left(\frac{\operatorname{LN}(UG^{\mathrm{q}})\,\operatorname{LN}(UG^{\mathrm{k}})^{\top}}{\sqrt{d_{\text{key}}}}\right) V,$$

where $V$ are the values of the head, which the normalization does not touch, in the symbols of [[Scaled dot-product attention]]. The source applies the LayerNorm to the queries and the keys before the dot product and reports that this prevents the divergence due to uncontrolled attention logit growth on an 8B parameter model (Section 2, Figure 1). In the source's models the LayerNorms have no bias and no centering, the bias terms being removed from the QKV projections following PaLM and all LayerNorms being applied without bias and centering; this improved accelerator utilization by 3% without quality degradation. The learned per-coordinate gain of layer normalization remains.

The source reports the motivation for the normalization: scaling the vision transformer beyond prior works gave divergent training loss after a few thousand steps, observed for models with around 8B parameters, caused by extremely large values in the attention logits, which lead to almost one-hot attention weights with near-zero entropy (Section 2). At Adam $10^{-3}$ the loss decreased as normal at first and then steadily increased within 2000 steps, and without the normalization the attention logits quickly grow to over $50000$ in magnitude, resulting in one-hot attention weights and unstable training losses and gradients; with the QK-normalization the higher learning rate $10^{-3}$ remains stable, where it was originally reduced with model scale (Appendix B, Figure 11).

```quote
To solve this, we adopt the approach of Gilmer et al. (2023), which applies LayerNorm (Ba et al., 2016) to the queries and keys before the dot-product attention computation. [...] Without normalization, attention logits quickly grow to over $50000$ in magnitude, resulting in one-hot attention weights after the softmax, and subsequently unstable training losses and gradients. [...] The effect on an 8B parameter model is shown in Figure 1, where normalization prevents divergence due to uncontrolled attention logit growth. [...] Following PaLM (Chowdhery et al., 2022), the bias terms were removed from the QKV projections and all LayerNorms were applied without bias and centering (Zhang and Sennrich, 2019).
```

> [!notation]
> - $U$ — the token vectors of the attention head: the input the queries and the keys are computed from. The source writes `X`.
> - $G$ — the learned weight matrices of the head: $G^{\mathrm{q}}$ maps $U$ to its queries and $G^{\mathrm{k}}$ to its keys. The source writes `W^{Q}` and `W^{K}`.
> - $\operatorname{LN}$ — the layer normalization of [[Layer normalization (definition)]], applied to each query and key row before the dot product. The source writes `LN`.
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.
> - $d_{\text{key}}$ — the query/key dimension: the dimension of the queries and keys by which the logits are divided. The source writes `d`.
> - $V$ — the matrix of the value rows of the head, which the normalization does not touch, as in [[Scaled dot-product attention]].

## Remarks

- The source calls the technique QK normalization and attributes the approach to Gilmer et al. (2023) (Section 2); [[wortsman2023small]] uses the name qk-layernorm for it. [[QK-norm]] records the variant of [[henry2020query]], which normalizes each query and key row to unit $\ell_2$ norm along the head dimension and scales the resulting cosine similarities by a learned scalar, so that its logits are bounded by construction; here the source applies LayerNorm and keeps the $1/\sqrt{d_{\text{key}}}$ scaling. The hub "Network components" plans both as entries of the family of normalization layers.
- In the source's models the LayerNorms are applied without bias and centering (Section 2), which is why `centres` is false; the learned per-coordinate gain remains.
- [[wortsman2023small]] reproduces the attention logit growth that motivates the technique at small scale and high learning rates, and reports that qk-layernorm mitigates it.
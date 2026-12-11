---
type: definition
kind: object
family: normalization
summary: "Query-key normalization: each query and key is divided by its Euclidean norm along the head dimension before the attention dot product, so the logits are the cosine similarities of the queries and keys times a learned gain."
axis: architecture
source: "[[henry2020query]]"
locator: "Section 2, Eq. (2); Section 3, Eqs. (4) to (5)"
normalizes-over: features
centres: false
learned-scale: true
learned-shift: false
batch-statistics: false
review: draft
---

**Query-key normalization** (QKNorm) is the normalization of the queries and keys of one attention head, applied before their product forms the attention logits. Each query row of a head is divided by its own Euclidean norm along the head dimension, and each key row likewise, so that the logits are no longer the dot products of the queries and keys but a scaled-up version of their cosine similarities. With $\hat{Q}$ the matrix of the normalized query rows of the head and $\hat{K}$ that of the normalized keys, and $g$ a scalar learned with the rest of the network, the attention of [[Scaled dot-product attention]] becomes

$$\operatorname{softmax}\left(g\,\hat{Q}\hat{K}^\top\right) V,$$

in place of the dot products divided by the square root of the embedding dimension. Because a cosine similarity lies in $[-1, 1]$, the normalization bounds the inputs of the softmax, and the learned gain $g$ scales them up from there. The source initializes $g$ at $\log_2(s^2 - s)$, with $s$ the 97.5th percentile training-sequence length, as a rule of thumb (Section 3, Eq. (3)).

```quote
Specifically, we apply $\ell_{2}$ normalization along the head dimension of each query and key matrix prior to multiplying them and then scale up by a learnable parameter instead of dividing by the square root of the embedding dimension. [...] QKNorm applies $\ell_{2}$ normalization to $Q$ and $K$ only, and it does so along the head dimension [...] The attention operation thus changes from [...] to $$\textnormal{softmax}(g*\hat{Q}\hat{K}^{T})V$$ where $\hat{Q}$ and $\hat{K}$ are $Q$ and $K$ with $\ell_{2}$-normalization applied along their head dimensions and $g$ is a learnable scalar parameter initialized with $g_{0}$ as computed in (3).
```

> [!notation]
> - $\hat{Q}$ — the matrix of the query rows of one attention head, each divided by its own Euclidean norm: the $\ell_2$ normalization along the head dimension. The source writes `$\hat{Q}$`.
> - $\hat{K}$ — the matrix of the key rows of one attention head, each divided by its own Euclidean norm. The source writes `$\hat{K}$`.
> - $g$ — the scalar that scales the normalized logits, learned with the rest of the network. The source writes `g`.
> - $V$ — the matrix of the value rows of the head, which the normalization does not touch, as in [[Scaled dot-product attention]].
> - $s$ — the 97.5th percentile sequence length across the training data, which sets the initialization of $g$. The source writes `L`, which is the depth of a network in this wiki.

## Remarks

- The normalization acts on activations: it divides the query and key vectors that the projections produced. The values $V$ are left unnormalized; the source's ablation reports that $\ell_2$-normalizing $V$ as well scores 0.90 BLEU lower on IWSLT'15 English-to-Vietnamese (Appendix C, Table 6).
- It complements layer normalization, which the model keeps, in contrast to ScaleNorm, which replaces it (Section 2).
- The learned scale $g$ matters: with it removed, so that the logits are plain cosine similarities within $[-1, 1]$, the source reports the largest performance drop of its ablations, from 33.24 to 24.53 BLEU on IWSLT'15 English-to-Vietnamese (Appendix C, Table 6).
- The source reports improvements on five low-resource translation pairs with models of 31M to 48M parameters, and says that whether the benefits hold with more training data or in high-resource settings is left to future work (Sections 4 and 5).

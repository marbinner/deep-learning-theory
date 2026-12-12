---
type: definition
kind: object
family: token-mixer
aliases: [Linformer]
summary: "Attention whose keys and values are projected to a fixed length, linear in the sequence length."
axis: architecture
source: "[[wang2020linformer]]"
locator: "Section 4, Eq. (7); the sharing strategies, Additional Efficiency Techniques; the approximation, Theorem 2"
mechanism: softmax-attention
cost-in-length: linear
state: growing
key-value-sharing: latent
built-from: "[[Multi-head attention]]"
review: draft
---

A **Linformer attention** layer is the linear self-attention of [[wang2020linformer]], which acts on a sequence of $n$ token vectors collected in the $n \times d_{\text{model}}$ matrix $Z$ and computes, for head $i$,

$$\overline{\mathrm{head}}_{i} = \mathrm{Attention}\bigl(QP_{i}^{\mathrm{q}},\; E_{i} ZP_{i}^{\mathrm{k}},\; F_{i} ZP_{i}^{\mathrm{v}}\bigr),$$

where $P_{i}^{\mathrm{q}}, P_{i}^{\mathrm{k}} \in \mathbb{R}^{d_{\text{model}} \times d_{\text{key}}}$ and $P_{i}^{\mathrm{v}} \in \mathbb{R}^{d_{\text{model}} \times d_{\text{value}}}$ are the projections of [[Multi-head attention]], $E_{i}, F_{i} \in \mathbb{R}^{n \times \kappa}$ are learned projection matrices that project the $n$ keys and the $n$ values to $\kappa$ rows each, and $\mathrm{Attention}$ is the [[Scaled dot-product attention]],

$$\mathrm{Attention}(Q, C, V) = \operatorname{softmax}\!\left(\frac{QC^\top}{\sqrt{d_{\text{key}}}}\right) V.$$

The projected keys $E_{i} ZP_{i}^{\mathrm{k}}$ are $n \times \kappa$, so the context matrix $\bar{P}$ of the head is $n \times \kappa$ in place of the $n \times n$ matrix of the exact attention, and the head costs $O(n\kappa)$ time and space rather than $O(n^2)$: with $\kappa$ fixed, the layer is linear in the length of the sequence. The source proves (Theorem 2) that for $\kappa = \min\{\Theta(9d\log(d)/\varepsilon^2),\, 5\Theta(\log(n)/\varepsilon^2)\}$ there exist projections for which, row by row of the pre-softmax scores, the output of the projected head is within a relative error $\varepsilon$ of the output of the exact head: for every row $u$ of $QP_{i}^{\mathrm{q}}(ZP_{i}^{\mathrm{k}})^\top/\sqrt{d_{\text{key}}}$,

$$\mathbb{P}\Bigl(\bigl\lVert \operatorname{softmax}(uE_{i}^\top)\, ZP_{i}^{\mathrm{v}} - \operatorname{softmax}(u)\, ZP_{i}^{\mathrm{v}} \bigr\rVert \le \varepsilon\,\lVert \operatorname{softmax}(u) \rVert\, \lVert ZP_{i}^{\mathrm{v}} \rVert\Bigr) > 1 - o(1).$$

Equation (7) carries a pair $E_i, F_i$ per head; the source also defines three sharing strategies — headwise (one pair $E$, $F$ per layer), key-value (one matrix $E = F$ per layer) and layerwise (one matrix $E = F$ for the whole model) — and experiments with them, without saying which is the default.

> [!notation]
> - $Z$ — the token vectors of the input sequence: the $n \times d_{\text{model}}$ matrix whose rows the layer acts on.
> - $E_i$ — the key projection of head $i$: a learned $n \times \kappa$ matrix that projects the $n$ keys to $\kappa$ rows. The source writes `E_i`.
> - $F_i$ — the value projection of head $i$: a learned $n \times \kappa$ matrix that projects the $n$ values to $\kappa$ rows. The source writes `F_i`.
> - $\kappa$ — the projected dimension: the number of rows the keys and the values are projected to, fixed and small compared with $n$ in the experiments. The source writes `k`.
> - $u$ — a row of the pre-softmax scores of the exact head: a row vector of $QP_{i}^{\mathrm{q}}(ZP_{i}^{\mathrm{k}})^\top/\sqrt{d_{\text{key}}}$, one for each query token.
> - $\varepsilon$ — the error of the approximation of Theorem 2 of the source: the relative error the projected head's output is kept within of the exact one, measured against $\lVert \operatorname{softmax}(u) \rVert\, \lVert ZP_{i}^{\mathrm{v}} \rVert$.
> - $\delta$ — the small constant of the Johnson–Lindenstrauss construction of the projections of Theorem 2 of the source: $E_i = \delta R$ and $F_i = \mathrm{e}^{-\delta} R$, so $\delta$ scales the first projection and is the opposite of the exponent of $\mathrm{e}$ in the second; the source fixes it in its Appendix B at $\delta = 1/2^n$ and later takes it small enough that $\lVert \exp(\delta u R) - \exp(\delta u) R \rVert = o(\lVert \exp(u) \rVert)$.
> - $\bar{P}$ — the context mapping matrix of the layer: the $n \times \kappa$ matrix $\operatorname{softmax}(QC^\top/\sqrt{d_{\text{key}}})$ that the projected queries attend with, in place of the $n \times n$ matrix of [[Scaled dot-product attention]].
> - $\overline{\mathrm{head}}_{i}$ — the linear self-attention of head $i$: the attention the layer computes on the projected keys and values.

```quote
The main idea of our proposed linear self-attention (Figure 2) is to add two linear projection matrices $E_{i},F_{i}\in\mathbb{R}^{n\times k}$ when computing key and value. [...] We first project the original $(n\times d)$-dimensional key and value layers $KW_{i}^{K}$ and $VW_{i}^{V}$ into $(k\times d)$-dimensional projected key and value layers. We then compute an $(n\times k)$-dimensional context mapping matrix $\bar{P}$ using scaled dot-product attention. [...] Finally, we compute context embeddings for each headi using $\bar{P}\cdot(F_{i}VW_{i}^{V})$. Note the above operations only require $O(nk)$ time and space complexity. Thus, if we can choose a very small projected dimension $k$, such that $k\ll n$, then we can significantly reduce the memory and space consumption.
```

## Remarks

- **What the source writes.** The source writes the sequence length `n`, the embedding dimension `d_m` and the projection dimensions `d`, `d_k`, `d_v`, and gives the head in its own symbols as Eq. (7): its `Q`, `K`, `V` are the matrices of token embeddings, and the projections of [[Multi-head attention]] stand before its $E_i$ and $F_i$, as $E_i K W_i^K$ and $F_i V W_i^V$. The source's `k` is the projected dimension, written $\kappa$ here because the wiki reserves `k` for an index; its `h` is the number of heads, as in [[Multi-head attention]].
- **The sharing strategies.** Equation (7) carries a pair $E_i, F_i$ per head. The source also defines three sharing strategies and experiments with them (Additional Efficiency Techniques): headwise sharing takes $E_i = E$ and $F_i = F$ across all heads of a layer; key-value sharing takes one matrix $E_i = F_i = E$ per layer; layerwise sharing takes one matrix $E = F$ across all layers, heads and both key and value. It does not say which is the default. In a 12-layer, 12-head model the three introduce 24, 12 and 1 distinct projection matrices. The source also suggests a projected dimension that differs per head and layer, smaller in the higher layers whose spectra are more skewed, and non-linear projections such as mean/max pooling or a convolution with kernel and stride `n/k` in the source's symbols.
- **The approximation.** Theorem 1 of the source shows that the $n \times n$ context mapping matrix `P` of [[Scaled dot-product attention]] is well approximated by a matrix of rank $\Theta(\log n)$. Theorem 2 shows that the projected head with the $\kappa$ of the statement above approximates the exact head row by row of the pre-softmax scores, in the relative error $\varepsilon$ the statement names, with probability above $1 - o(1)$. The projections the theorem constructs are of the Johnson–Lindenstrauss form: $E_i = \delta R$ and $F_i = \mathrm{e}^{-\delta} R$ for a small constant $\delta$ and a random matrix $R$ with independent standard-normal entries divided by $\sqrt{\kappa}$. The projections of the trained model are learned, and what a trained layer represents the source does not claim.
- **The mechanism, the cost and what it is not.** The layer keeps the softmax of [[Scaled dot-product attention]], so its weights are a distribution over the $\kappa$ projected positions: the mechanism is `softmax-attention` computed at a linear cost, not the kernel form of the [[Linear attention model (definition)|linear attention model]], which removes the softmax, nor the random features of the [[Performer attention|Performer]], which approximate the softmax kernel. With $\kappa$ fixed the per-layer time and space is $O(n\kappa)$, linear in the sequence length, against $O(n^2)$ for the exact attention; the source reports inference times and memory for sequence lengths up to 65536 (Table 3).
- The source pretrains and fine-tunes a model that it compares against RoBERTa, with the masked-language-modeling objective (Sections 5.1 and 5.2); it does not describe causal masking or call its model an encoder.

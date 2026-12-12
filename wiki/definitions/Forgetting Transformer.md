---
type: definition
kind: object
family: token-mixer
summary: "Softmax attention whose logits carry, on top of the query-key dot product, the logarithm of the product of one data-dependent scalar forget gate at every position between the two tokens."
axis: architecture
source: "[[lin2025forgetting]]"
locator: "Section 3, Eq. (11); the matrix form, Eqs. (12) and (13); the multi-head gate parameters, the last paragraph of Section 3"
mechanism: softmax-attention
cost-in-length: quadratic
key-value-sharing: none
review: draft
---

A **forgetting attention** layer is a [[Scaled dot-product attention]] layer whose logits carry, on top of the query-key dot product, a bias that is the sum of the logarithms of one scalar *forget gate* of every position between the query and the key. On a causal sequence of $T$ token vectors $a_1, \dots, a_T$, with $a_s \in \mathbb{R}^{d_{\text{model}}}$, one head computes the gate of each position as

$$g_s = \operatorname{sigmoid}\!\left(\omega^\top a_s + \beta_0\right) \in (0,1),$$

a scalar linear in the token of that position, and its output at the query of position $m$ is

$$u_m = \frac{\sum_{r=1}^{m} \exp\!\left(q_m^\top c_r + \sum_{l=r+1}^{m} \log g_l\right) v_r}{\sum_{r=1}^{m} \exp\!\left(q_m^\top c_r + \sum_{l=r+1}^{m} \log g_l\right)},$$

where $q_m$, $c_r$ and $v_r$ are the query of position $m$ and the key and the value of position $r$, linear projections of the token vectors, and $\omega \in \mathbb{R}^{d_{\text{model}}}$ and $\beta_0$ are learned. Multiplying the weight that the key of position $r$ carries by the product $G_{mr} = \prod_{l=r+1}^{m} g_l$ of the gates of the positions between the two tokens is the same as adding $\log G_{mr}$ to the logit, so the layer is the [[Scaled dot-product attention]] of the same queries, keys and values with the bias $\beta_{mr} = \sum_{l=r+1}^{m} \log g_l$ added to its scores before the row-wise softmax. Every position between the query and a key down-weights that key, the weight falling with the number of positions in between and with how small the gates of those positions are, since every $g_l$ lies in $(0,1)$. A layer of $h$ heads keeps one set of $\omega$ and $\beta_0$ per head, so its heads forget at their own rates.

> [!notation]
> - $T$ — the length of the sequence, in tokens. The source writes `L`.
> - $s$ — a position in the sequence, from $1$ to $T$: the position of a gate. The source writes `t`.
> - $a_s$ — the token vector at position $s$: the input of the layer. The source writes `x_t`.
> - $g_s$ — the forget gate at position $s$: a scalar in $(0,1)$ computed from the token of that position. The source writes `f_t`.
> - $\omega$ — the weight vector of the linear layer that computes the forget gate. The source writes `w_f`.
> - $\beta_0$ — the bias of that linear layer. The source writes `b_f`.
> - $\beta_{mr}$ — the bias the gates add to the logit of the query of position $m$ on the key of position $r$: $\beta_{mr} = \log G_{mr}$. The source writes `D_ij`.
> - $G_{mr}$ — the product of the gates of the positions after the key of position $r$ and up to the query of position $m$. The source writes `F_ij`.
> - $q_m$ — the query of position $m$. The source writes `q_i`.
> - $c_r$ — the key of position $r$. The source writes `k_j`, a letter the wiki uses for an index over units, features or coordinates.
> - $v_r$ — the value of position $r$. The source writes `v_j`.
> - $u_m$ — the output of the head at position $m$. The source writes `o_i`.
> - $h$ — the number of heads of a multi-head layer.
> - $\operatorname{sigmoid}$ — the logistic sigmoid, $x \mapsto 1/(1 + \mathrm{e}^{-x})$. The source writes `σ`.

```quote
Our proposed model, the Forgetting Transformer (FoX), features a modified softmax attention mechanism with a forget gate. We name this attention mechanism Forgetting Attention. [...] we first compute a scalar forget gate $f_{t}=\sigma({\bm{w}}_{f}^{\top}{\bm{x}}_{t}+b_{f})\in{\mathbb{R}}$ for each timestep $t$. The output of the attention is then [...] where $F_{ij}=\prod_{l=j+1}^{i}f_{l}$ and $D_{ij}=\log F_{ij}=\sum_{l=j+1}^{i}\log f_{l}$. This can be written in matrix form: [...] For multi-head attention with $H$ heads, we maintain $H$ instances of forget gate parameters $\{{\bm{w}}_{f}^{(h)}\}_{h=1}^{H}$ and $\{b_{f}^{(h)}\}_{h=1}^{H}$ and compute the forget gate values $\{f^{(h)}_{t}\}_{h=1}^{H}$ separately for each head.
```

## Remarks

- The form is taken over from gated linear attention. In the parallel form of a [[Linear attention model (definition)|linear attention]] layer whose state is decayed at every step, the weight of a key is multiplied by the product of the gates of the positions between it and the query, Eq. (10) of the source; putting the exponential dot-product kernel of [[Scaled dot-product attention]] back in place of the kernel of that layer is what gives the layer above (Section 2.2 and Section 3). The gate of [[Gated linear attention]] is a row vector with one entry for each key coordinate of the state: row $j$ of the state is multiplied by entry $j$ of the gate. The gated linear attention layer of Section 2.2 of the source keeps its own normalizing sum, the extra recurrence of Eqs. (7) to (9) of that section and the denominator of Eq. (10), whose parallel form the source derives in the same way as the normalization-free version of GLA and Mamba-2; the source says that most gated variants of linear attention in the literature, GLA and Mamba-2 among them, have no such term and that it keeps one in order to stay close to softmax attention. The gate here is one scalar of a position, and the normalization is the softmax's (Section 2.2).
- The bias makes the layer a data-dependent and learnable version of a distance bias on the logits, as the source reads it. The source says ALiBi is equivalent to using a fixed, head-specific, data-independent forget gate, one exponential of a fixed slope of its own per head, and it verifies the superiority of data-dependent forget gates over ALiBi; its measurements show a data-dependent gate beating a data-independent gate and a fixed one, the last being a data-independent gate whose bias is no longer updated (Section 3, Section 4.5 and Figure 7).
- The layer carries no positional encoding of its own: the source uses neither a rotary nor any other positional embedding for its models by default, and reports that adding a rotary encoding improves its LLaMA-architecture variant slightly and its "Pro" variant not at all (Section 3 and Section 4.5, Table 3).
- Because the bias of a query on a key is a sum of one term per position, the source computes it from the cumulative sums of the log gates, the bias being the difference of the two cumulative sums at the two positions, so that a kernel in the style of FlashAttention (Dao, 2023) adds it to a logit as the logit is formed and never writes the $T \times T$ matrix of the biases to the GPU's high-bandwidth memory; the source says the computation and the parameters the gates add, they being scalars and not vectors, are negligible (Section 3 and Appendix E).
- The gate of a position is a function of the token of that position alone, Eq. (11) of the source giving the query-key logits and the gates as separate sums, and the source reports that the two heads it visualizes behave differently: the one with the strong decay, whose gate entries are mostly near zero, attends to local entries, and the one with the weaker decay spreads its attention over the whole context (Section 4.2, Figure 3).
- The source trains two blocks around the layer: the LLaMA block with its rotary encoding replaced by the forget gates, and a "Pro" block that adds an output gate, an output normalization, a query-key normalization and a simplified data-dependent token shift of the keys and of the values, with the feed-forward layers narrowed to keep the number of parameters (Section 3 and Appendix A). Neither block is part of the definition of the layer.
- **Left empty.** The entry leaves `state` empty: the layer reads the queries, keys and values of the positions before it, as softmax attention does, and the source says nothing about what it keeps of the past while it generates. It leaves `variant-of` empty as well: the source names no one earlier entry that the layer changes, although it sets the mechanism against gated linear attention and against ALiBi.

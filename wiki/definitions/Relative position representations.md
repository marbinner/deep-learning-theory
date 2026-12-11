---
type: definition
kind: object
family: positional-encoding
summary: Learned vectors added inside the attention layer to the key and to the value of every pair of positions, indexed by the offset between the two positions clipped to a maximum distance.
axis: architecture
source: "[[shaw2018self]]"
locator: "Sections 3.1–3.2, Eqs. (3)–(4)"
scheme: relative
learned: yes
applied-to:
about: ["[[Positional encoding]]"]
review: draft
---

A **relative position representation** is the positional encoding of [[shaw2018self]], applied inside the attention layer rather than to the input: instead of one vector per position added to the token, the layer adds to the key and to the value of every pair of positions two learned vectors that depend on the pair alone. The input is a sequence of token vectors and the head's output at the position $\mathrm{pos}_{\mathrm{q}}$ is

$$z_{\mathrm{pos}_{\mathrm{q}}} = \sum_{s=1}^{n} \alpha_{\mathrm{pos}_{\mathrm{q}} s} (x_s \mathbf{W}_V + \mathbf{a}^V_{\mathrm{pos}_{\mathrm{q}} s}), \qquad \alpha_{\mathrm{pos}_{\mathrm{q}} s} = \frac{\exp e_{\mathrm{pos}_{\mathrm{q}} s}}{\sum_{v=1}^{n} \exp e_{\mathrm{pos}_{\mathrm{q}} v}}, \qquad e_{\mathrm{pos}_{\mathrm{q}} s} = \frac{x_{\mathrm{pos}_{\mathrm{q}}} \mathbf{W}_Q (x_s \mathbf{W}_K + \mathbf{a}^K_{\mathrm{pos}_{\mathrm{q}} s})^\top}{\sqrt{d_{\text{head}}}},$$

where $\mathbf{W}_Q$, $\mathbf{W}_K$ and $\mathbf{W}_V$ are the projection matrices of the head — query, key and value — and $\mathbf{a}^K_{\mathrm{pos}_{\mathrm{q}} s}$, $\mathbf{a}^V_{\mathrm{pos}_{\mathrm{q}} s}$ are the two representations of the pair $(\mathrm{pos}_{\mathrm{q}}, s)$: the first is added to the key inside its product with the query, the second to the value inside the sum the head takes. For a linear sequence the pair is described by its offset, the distance between the two positions clipped to the maximum distance $\kappa$:

$$\mathbf{a}^K_{\mathrm{pos}_{\mathrm{q}} s} = \mathbf{w}^K_{\operatorname{clip}(s - \mathrm{pos}_{\mathrm{q}},\, \kappa)}, \qquad \mathbf{a}^V_{\mathrm{pos}_{\mathrm{q}} s} = \mathbf{w}^V_{\operatorname{clip}(s - \mathrm{pos}_{\mathrm{q}},\, \kappa)}, \qquad \operatorname{clip}(u, \kappa) = \max(-\kappa, \min(\kappa, u)),$$

where $\mathbf{w}^K_{-\kappa}, \dots, \mathbf{w}^K_\kappa$ and $\mathbf{w}^V_{-\kappa}, \dots, \mathbf{w}^V_\kappa$ are the two learned tables, one vector per offset, and the source takes the dimension of the vectors to equal the head's dimension. The clipping distance is $16$ in the source's base model and $8$ in its big model. The source hypothesises that precise relative position information is not useful beyond the clipping distance, and states that clipping the distance lets the model generalize to sequence lengths not seen during training, a generalization it does not measure. The two vectors act in different places: the source's ablation on English-to-German translation reports that keeping the first alone matches keeping both, while dropping the first costs 0.5 BLEU and dropping the second costs none.

> [!notation]
> - $x_{\mathrm{pos}_{\mathrm{q}}}$ — the token vector at the position $\mathrm{pos}_{\mathrm{q}}$ of the input sequence of a [[Multi-head attention|self-attention]] layer. The source writes the sequence `x=(x_{1},\ldots,x_{n})`.
> - $z_{\mathrm{pos}_{\mathrm{q}}}$ — the output of the attention layer at the position of the query.
> - $\alpha_{\mathrm{pos}_{\mathrm{q}} s}$ — the attention weight the head gives the element at position $s$ when it computes its output at position $\mathrm{pos}_{\mathrm{q}}$.
> - $e_{\mathrm{pos}_{\mathrm{q}} s}$ — the compatibility of the pair of positions $\mathrm{pos}_{\mathrm{q}}$ and $s$, before the softmax.
> - $\mathbf{W}_Q$ — the query projection matrix of the head; $\mathbf{W}_K$ and $\mathbf{W}_V$ its key and value projection matrices. The source writes them `W^{Q}`, `W^{K}`, `W^{V}`.
> - $d_{\text{head}}$ — the dimension of a query or a key of the head, the dimension of the layer's output. The source writes `d_{z}`.
> - $\mathbf{a}^K_{\mathrm{pos}_{\mathrm{q}} s}$ — the relative position representation of the pair $(\mathrm{pos}_{\mathrm{q}}, s)$ that is added to its key inside the product with the query; $\mathbf{a}^V_{\mathrm{pos}_{\mathrm{q}} s}$ is the representation added to its value inside the sum the head takes.
> - $\mathrm{pos}_{\mathrm{q}}$ — the position of the query token in the sequence.
> - $s$ — the position of a token of the sequence that the head attends to, from $1$ to the length of the sequence.
> - $v$ — a summation index over the positions of the sequence, in the denominator of the softmax.
> - $\operatorname{clip}(u, \kappa)$ — the clipping of the offset $u$ to the interval $[-\kappa, \kappa]$: the offset that is larger in absolute value becomes $\pm\kappa$.
> - $\kappa$ — the clipping distance of the offsets, $16$ in the base model and $8$ in the big model of the source.
> - $u$ — an offset between two positions, the argument that the clipping acts on.
> - $\mathbf{w}^K_{-\kappa}$ — the first vector of the learned table added to the keys: the table has one vector per offset from $-\kappa$ to $\kappa$. The source writes the tables `w^{K}=(w^{K}_{-k},\ldots,w^{K}_{k})` and `w^{V}=(w^{V}_{-k},\ldots,w^{V}_{k})`; the vectors of the value table are written $\mathbf{w}^V$ with the same subscript.

```quote
For linear sequences, edges can capture information about the relative position differences between input elements. The maximum relative position we consider is clipped to a maximum absolute value of $k$. We hypothesized that precise relative position information is not useful beyond a certain distance. [...] Therefore, we consider $2k+1$ unique edge labels. [...] We then learn relative position representations $w^{K}=(w^{K}_{-k},\ldots,w^{K}_{k})$ and $w^{V}=(w^{V}_{-k},\ldots,w^{V}_{k})$.
```

## Remarks

- The source defines the pair of vectors $\mathbf{a}^K_{\mathrm{pos}_{\mathrm{q}} s}$ and $\mathbf{a}^V_{\mathrm{pos}_{\mathrm{q}} s}$ as the edge representations of relation-aware self-attention, in which every pair of input elements carries its own vector; the relative position representations are the special case of a linear sequence, in which the edge of the pair is indexed by its clipped offset (Sections 3.1 and 3.2). The source writes the offset as `j-i`, the key's position minus the query's, and takes the dimension of the edge vectors to equal the head's dimension, `d_{a}=d_{z}` (Section 3.1).
- In the efficient implementation of Section 3.3 the compatibility splits into a content term and a position term, so both stay matrix multiplications, and the tables are shared across the heads, which stores them once for the whole layer; the implementation cost a modest 7% decrease in steps per second in the machine-translation experiments, where the big model kept the same model and batch sizes on P100 GPUs as Vaswani et al. and the base model trained on 8 K40 GPUs. The base model of the experiments kept unique edge representations per layer and head, and the big model unique per layer (Section 4.1).
- On WMT 2014 translation the encoding replaced the sinusoidal position encodings of the baseline, and the source reports no benefit from adding sinusoidal encodings on top of it (Section 4.2). BLEU on the base model varies by at most 0.1 over the clipping distances $k \in \{2, 4, 16, 64, 256\}$ the paper tried (Table 2), and the paper does not measure the behaviour of the trained encoding at sequence lengths beyond those it was trained on.
- The [[T5 relative position bias]] takes the same relative-position idea further: it adds a single learned scalar per offset bucket to each attention logit, chosen by a bucket of the offset rather than by the offset itself, and shares the scalars across layers, so that no separate value vector is added inside the sum the head takes.
---
type: definition
kind: object
family: token-mixer
summary: "A multi-head attention layer whose scores are the difference of two softmax attention maps, the second weighted by a learnable scalar, of the Differential Transformer."
axis: architecture
source: "[[ye2024differential]]"
locator: "Section 2.1, Eqs. (1) and (2)"
mechanism: softmax-attention
cost-in-length: quadratic
state: growing
key-value-sharing: none
variant-of: "[[Multi-head attention]]"
review: draft
---

A **differential attention** layer is a [[Multi-head attention]] layer whose score matrix is the difference of two softmax attention maps: the queries and the keys are each projected in two groups, two softmax attention maps are computed from the two pairs of groups, the second map multiplied by a learnable scalar is subtracted from the first, and the result weights one matrix of values. On a sequence of $N$ token vectors, collected in the $N \times d_{\text{model}}$ matrix $Z$, one head computes

$$[Q_1; Q_2] = Z G^{\mathrm{q}}, \qquad [C_1; C_2] = Z G^{\mathrm{c}}, \qquad V = Z G^{\mathrm{v}},$$

$$\operatorname{DiffAttn}(Z) = \left(\operatorname{softmax}\!\left(\frac{Q_1 C_1^\top}{\sqrt{d_{\text{key}}}}\right) - \kappa \operatorname{softmax}\!\left(\frac{Q_2 C_2^\top}{\sqrt{d_{\text{key}}}}\right)\right) V,$$

where $[Q_1; Q_2]$ is the concatenation of the two groups along the columns, so that each group has $d_{\text{key}}$ columns, and $G^{\mathrm{q}}, G^{\mathrm{c}}, G^{\mathrm{v}} \in \mathbb{R}^{d_{\text{model}} \times 2 d_{\text{key}}}$ are learned. The scalar $\kappa$ is itself a function of learned parameters,

$$\kappa = \exp(\kappa_1^\top \kappa_2) - \exp(\kappa_3^\top \kappa_4) + \kappa_{\text{init}},$$

with $\kappa_1, \kappa_2, \kappa_3, \kappa_4 \in \mathbb{R}^{d_{\text{key}}}$ and a constant $\kappa_{\text{init}} \in (0, 1)$. In a multi-head layer each head $i$ has its own projections $G_i^{\mathrm{q}}, G_i^{\mathrm{c}}, G_i^{\mathrm{v}}$, the scalar is shared between the heads of a layer, the output of each head is normalized by [[RMSNorm]] and multiplied by $1 - \kappa_{\text{init}}$, the normalized heads are concatenated and projected by a learned matrix $G^{\mathrm{out}}$, and the number of heads is $h = d_{\text{model}} / (2 d_{\text{key}})$, half the number of heads of a multi-head attention layer of the same width whose heads have dimension $d_{\text{key}}$, so that the layer has the same number of parameters and the same computational cost as that layer.

> [!notation]
> - $Z$ — the input: the $N \times d_{\text{model}}$ matrix whose rows are the token vectors.
> - $N$ — the number of tokens in the input sequence.
> - $G$ — the learned projections of the layer: $G^{\mathrm{q}}$ and $G^{\mathrm{c}}$ map the input to the two groups of queries and of keys, $G^{\mathrm{v}}$ to the values, and $G^{\mathrm{out}}$ projects the concatenated head outputs. Head $i$ has its own $G_i^{\mathrm{q}}$, $G_i^{\mathrm{c}}$ and $G_i^{\mathrm{v}}$.
> - $Q_1$, $Q_2$ — the two groups of queries: the first and the second half of the columns of $Z G^{\mathrm{q}}$.
> - $C_1$, $C_2$ — the two groups of keys: the first and the second half of the columns of $Z G^{\mathrm{c}}$.
> - $\kappa$ — the learnable scalar that weights the second attention map.
> - $\kappa_{\text{init}}$ — the constant at which the scalar is initialized.
> - $\kappa_1$, $\kappa_2$, $\kappa_3$, $\kappa_4$ — the learned vectors through which the scalar is reparameterized.
> - $\operatorname{DiffAttn}$ — the differential attention of one head: the map this note defines.

```quote
Specifically, the differential attention mechanism calculates attention scores as the difference between two separate $\mathrm{softmax}$ attention maps. The subtraction cancels noise, promoting the emergence of sparse attention patterns. [...] The differential attention mechanism maps query, key, and value vectors to outputs. We use query and key vectors to compute attention scores, and then compute a weighted sum of value vectors. The critical design is that we use a pair of $\mathrm{softmax}$ functions to cancel the noise of attention scores.
```

## Remarks

- The subtraction is the whole of the change to the attention map: each of the two maps is a scaled dot-product attention of the kind [[Scaled dot-product attention]] defines, and the second is subtracted rather than added. The values are shared between the two maps, so a head has one value projection of twice the width of a group's queries, not two value projections.
- The paper's default initialization of the scalar is $\kappa_{\text{init}} = 0.8 - 0.6 \exp(-0.3 (l - 1))$ at layer $l$, which is $0.2$ at the first layer and rises towards $0.8$ with depth; a constant initialization of $0.8$ or $0.5$ for every layer changes the validation loss little in its ablation (Table 6).
- The source writes the head dimension as `d`, the two groups of keys as `K_1` and `K_2`, the input as `X`, the projections as `W^Q`, `W^K`, `W^V` and `W^O`, and the scalar as `\lambda`; this note writes them as $d_{\text{key}}$, $C_1$ and $C_2$, $Z$, $G^{\mathrm{q}}$, $G^{\mathrm{c}}$, $G^{\mathrm{v}}$ and $G^{\mathrm{out}}$, and $\kappa$, because $d$ is the input dimension, $X$ is the matrix of training inputs, $W$ is the weight matrix of a layer and $\lambda$ is the strength of a penalty in the wiki's notation.
- The paper reports that differential attention can be computed with [[FlashAttention]], by running the two maps as two attention calls that share the values, and that its throughput is 5% to 12% lower than a transformer's with its customized kernel (Appendix A, Table 7).
- The paper states no theorem about what a differential attention layer computes; it supports the claim that the subtraction cancels attention noise by the measured attention scores of one retrieval task (Table 3) and by the downstream results of its language models.

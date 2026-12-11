---
type: definition
kind: object
family: token-mixer
aliases: [NSA]
summary: "Sparse attention whose keys and values for each query are replaced by a compression, a selection and a sliding-window branch, combined by a learned gate, of DeepSeek."
axis: architecture
source: "[[yuan2025native]]"
locator: "Section 3.2, Eq. (5)"
mechanism: softmax-attention
cost-in-length: other
state: growing
key-value-sharing: grouped
review: draft
---

A **native sparse attention** (NSA) layer is a [[Multi-head attention]] layer whose keys and values of a sequence are replaced, for each query, by a compact set built from three branches and summed through a learned gate: for the query $\mathbf{q}_t$ of position $t$, the layer computes

$$\mathbf{o}^{\star}_{t} = \sum_{b} \alpha_{t}^{b}\,\mathrm{Attn}\left(\mathbf{q}_t, \tilde{K}_t^{b}, \tilde{V}_t^{b}\right),$$

with $\mathrm{Attn}$ the scaled dot-product attention of [[Scaled dot-product attention]]. The three branches remap the preceding keys $\mathbf{k}_{:t}$ and values $\mathbf{v}_{:t}$ as follows.

- **Compression.** The keys, and likewise the values, are divided into blocks of length $s$ with stride $a$ along the sequence — the source usually adopts $a < s$, to mitigate information fragmentation — and each block is mapped to one compressed key by a learnable MLP $\psi$ with intra-block position encoding:

$$\tilde{K}^{\mathrm{cmp}}_t = \left\{\psi(\mathbf{k}_{ia+1:ia+s}) \;\middle|\; 0 \le i \le \left\lfloor \tfrac{t-s}{a} \right\rfloor \right\}.$$

- **Selection.** The attention scores of the compression branch score the blocks,

$$\mathbf{p}^{\mathrm{cmp}}_t = \operatorname{softmax}\left(\mathbf{q}_t^{\top}\tilde{K}^{\mathrm{cmp}}_t\right),$$

the scores are then aggregated into the scores of the selection blocks: when the two blocking schemes are the same, the selection scores are the compression scores, and when they differ the source sums the compression scores over the compression blocks that overlap each selection block, under the conditions $s \le \chi$, $a \mid s$ and $a \mid \chi$; and — when the key-value cache is shared, as in [[Grouped-query attention]] — the scores are summed over the heads of each group of query heads, giving one score per selection block and one selection shared across the group; the tokens of the $\kappa$ highest-scoring selection blocks of size $\chi$ are kept:

$$\tilde{K}^{\mathrm{slc}}_t = \operatorname{Cat}\left[\left\{\mathbf{k}_{i\chi+1:(i+1)\chi} \mid i \in \mathcal{I}_t\right\}\right],$$

where $\mathcal{I}_t$ is the set of the $\kappa$ selected block indices, ranked by the shared scores.

- **Sliding window.** The $\zeta$ most recent keys and values are kept as they are,

$$\tilde{K}^{\mathrm{win}}_t = \mathbf{k}_{t-\zeta:t}, \qquad \tilde{V}^{\mathrm{win}}_t = \mathbf{v}_{t-\zeta:t}.$$

Each branch has its own keys and values, which the source provides to prevent shortcut learning across branches and the gradient interference between local and long-range pattern recognition, and the gate scores $\alpha_{t}^{b} \in [0,1]$ are computed from the input features by an MLP with a sigmoid activation.

> [!notation]
> - $\mathbf{q}_t$ — the query of position $t$.
> - $\mathbf{k}$ — the keys of a sequence, $\mathbf{k}_{:t}$ those of the positions up to $t$.
> - $\mathbf{v}$ — the values of a sequence, $\mathbf{v}_{:t}$ those of the positions up to $t$.
> - $\mathrm{Attn}$ — the attention of [[Scaled dot-product attention]]: the softmax-weighted sum of the values.
> - $\mathbf{o}^{\star}_{t}$ — the output of the layer for the query at position $t$.
> - $\alpha_{t}^{b}$ — the gate score of branch $b$ for the query at position $t$: an MLP of the input features, through a sigmoid.
> - $s$ — the length of a compression block.
> - $a$ — the stride between two adjacent compression blocks; the source usually adopts $a < s$.
> - $\psi$ — the learnable MLP that maps the keys of one compression block to one compressed key; it carries an intra-block position encoding.
> - $\mathbf{p}^{\mathrm{cmp}}_t$ — the attention scores of the query against the compressed keys.
> - $\chi$ — the length of a selection block.
> - $\kappa$ — the number of selection blocks kept.
> - $\mathcal{I}_t$ — the set of the $\kappa$ block indices that the selection branch keeps, ranked by the shared scores.
> - $\zeta$ — the length of the sliding window.
> - $\operatorname{Cat}$ — concatenation.

```quote
NSA have three mapping strategies $\mathcal{C}=\{\text{cmp},\text{slc},\text{win}\}$, representing compression, selection, and sliding window for keys and values. $g_{t}^{c}\in[0,1]$ is the gate score for corresponding strategy $c$, derived from input features via an MLP and sigmoid activation. [...] Specifically, we maintain recent tokens $\tilde{K}_{t}^{\text{win}}=\mathbf{k}_{t-w:t},\tilde{V}_{t}^{\text{win}}=\mathbf{v}_{t-w:t}$ in a window $w$, and isolate attention computations of different information sources (compression tokens, and selected tokens, sliding window) into separate branches. These branch outputs are then aggregated through a learned gating mechanism. [...] Together with the compression, selection, and sliding window mechanisms described above, this forms the complete algorithmic framework of NSA.
```

## Remarks

- **Cost in length.** The source keeps the total number of remapped keys and values `N_t` far below `t`: the selection branch ($\kappa$ blocks of $\chi$ tokens) and the window ($\zeta$ tokens) are constant in $t$, while the compression branch has $\lfloor (t-s)/a \rfloor$ blocks and grows with $t$, so `N_t` grows with $t$ but stays far below it. The source states no complexity class, so this note records `other` for the catalogue property; the branch counts above are its reading of how the cost grows with $t$.
- **Shared cache.** When the key-value cache is shared across the heads of a group, as in [[Grouped-query attention]], the selection scores are summed over the heads of the group, so that all heads of the group select the same blocks and load the same blocks once during decoding (Section 3.3.2). The kernels exploit this with group-centric query loading and shared key-value fetching (Section 3.4).
- **In the source's notation.** The source writes the compressed, selected and windowed keys as `\tilde{K}_{t}^{\text{cmp}}`, `\tilde{K}_{t}^{\text{slc}}`, `\tilde{K}_{t}^{\text{win}}` and likewise for the values, the compression MLP as `\varphi`, the gate scores as `g_{t}^{c}`, and the number of heads in a group as `H`; this note writes them $\psi$ and $\alpha_{t}^{b}$ and drops the group-head count. The source writes `l` for the compression block length, `d` for its stride, `l'` for the selection block size and `w` for the window; this note writes them $s$, $a$, $\chi$ and $\zeta$.
- **What the definition does not say.** The paper gives the block sizes $s = 32$, stride $a = 16$, selection block size $\chi = 64$, selection count $\kappa = 16$ and window $\zeta = 512$ only for its 27B-parameter experiments (Section 4.1), not as part of the definition. The definition is of the layer, not of what a trained layer does with its selection.
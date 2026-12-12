---
type: definition
kind: object
family: token-mixer
summary: "A multi-head attention layer in which each token attends to a sliding window of a fixed size around it and, symmetrically, to a few pre-selected global tokens, so the cost grows linearly with the sequence length."
axis: architecture
source: "[[beltagy2020longformer]]"
locator: "Section 3.1"
mechanism: softmax-attention
cost-in-length: linear
state: growing
key-value-sharing: none
review: draft
---

**Longformer attention** is a [[Multi-head attention|multi-head attention]] layer in which the queries attend to a sparse set of keys: a sliding window around each query and a few pre-selected global tokens. With window size $\kappa$ and a set $G$ of global positions, the query at position $i$ keeps its score against the key at position $j$ when

$$j \in N(i) = \{\, j : |i - j| \le \kappa/2 \,\} \cup G, \qquad N(i) = [n_{\text{key}}] \ \text{ for } i \in G,$$

and masks it out otherwise: every head adds the mask

$$M_{ij} = \begin{cases} 0, & j \in N(i), \\ -\infty, & \text{otherwise} \end{cases}$$

to its scaled scores, so the head computes $\operatorname{softmax}(QC^\top/\sqrt{d_{\text{key}}} + M)\,V$ with the queries $Q$, keys $C$ and values $V$ of [[Scaled dot-product attention]]. The global attention is symmetric: a token in $G$ attends to all tokens across the sequence, and all tokens in the sequence attend to it. The layer uses two sets of projections: one set computes the scores of the sliding-window attention and a second, separate set those of the global attention, the second initialized with values that match the first. Since the number of global tokens is small and independent of the sequence length, the computation of the combined local and global attention is $O(n_{\text{key}})$, and the implementation computes only a fixed number of the diagonals of the score matrix, which is what makes the memory grow linearly with the sequence length. When the window size is the same in every layer, the receptive field at the top layer of $L$ stacked layers is $L\kappa$ positions, and $L\delta\kappa$ with a dilation of $\delta$ when the window and the dilation are fixed across the layers. The choice of global tokens is task-specific: the `[CLS]` token for classification, the question tokens for question answering.

> [!notation]
> - $N(i)$ — the set of positions that the query at position $i$ attends to.
> - $G$ — the set of positions of the global tokens.
> - $\kappa$ — the window size: $\kappa/2$ positions on each side of a query, so $\kappa + 1$ positions in all. The source writes `w`.
> - $\delta$ — the dilation of the sliding window: the gap between the positions the window keeps. The source writes `d`.
> - $M$ — the mask added to the scaled scores: entry $M_{ij}$ is $0$ when the query at position $i$ attends to position $j$ and $-\infty$ otherwise.

```quote
Given the importance of local context Kovaleva et al. (2019), our attention pattern employs a fixed-size window attention surrounding each token. [...] Given a fixed window size $w$, each token attends to $\frac{1}{2}w$ tokens on each side (Fig. 2(b)). The computation complexity of this pattern is $O(n\times w)$, which scales linearly with input sequence length $n$. [...] In our case, the windowed and dilated attention are not flexible enough to learn task-specific representations. Accordingly, we add "global attention" on few pre-selected input locations. Importantly, we make this attention operation symmetric: that is, a token with a global attention attends to all tokens across the sequence, and all tokens in the sequence attend to it. [...] Since the number of such tokens is small relative to and independent of $n$ the complexity of the combined local and global attention is still $O(n)$. [...] We use two sets of projections, $Q_{s}$, $K_{s}$, $V_{s}$ to compute attention scores of sliding window attention, and $Q_{g}$, $K_{g}$, $V_{g}$ to compute attention scores for the global attention.
```

## Remarks

- **Symbols.** The source writes `w` for the window size, `n` for the sequence length and `\ell` for the number of layers; this note writes $\kappa$, $n_{\text{key}}$ and $L$, following [[Sliding-window attention]]. It writes the source's global positions `G` as the set $G$, as [[BigBird attention]] does, the dilation `d` as $\delta$, and its two sets of projections `Q_s`, `K_s`, `V_s`, `Q_g`, `K_g`, `V_g` in words, because the wiki gives $Q$ and $V$ to the queries and values and $K$ to a kernel.
- **Dilation.** The window can be dilated: the positions it keeps are separated by gaps of size $\delta$, which raises the receptive field of $L$ layers from $L\kappa$ to $L\delta\kappa$ without increasing the computation (Section 3.1). In multi-headed attention the source found that different dilation configurations per head improve performance, some heads without dilation on the local context and others with dilation on the longer context (Section 3.1); in its character-level experiments dilation is applied to 2 heads only, growing across the layers (Section 4.1 and Appendix B, Table 12). The autoregressive mode of its CUDA kernel has each token attend to a window of previous tokens only (Appendix B).
- **Where the global tokens come from.** Specifying global attention is task-specific: the `[CLS]` token for classification, the question tokens for question answering, and the answer candidates on WikiHop (Sections 3.1 and 6). For coreference resolution the source used no global attention at all (Section 6.2). The ablations find that removing the global attention and the separate global projections lowers WikiHop accuracy from 73.8 to 65.5 (Section 6.5, Table 10).
- **What is kept of the past.** The sets $N(i)$ are subsets of the whole sequence, and the source describes no truncation of the past; it does not discuss the decoding state or its memory. Read as a definition of what the layer needs at generation, this makes the state grow with the sequence length: the keys and values of the positions that a later query reaches are needed, and their number rises with the sequence length. The catalogue value `state: growing` records that reading of the definition, not a statement of the paper.
- **What the definition does not fix.** The definition is a pattern on the keys that a query attends to; the number of heads and the window sizes per layer belong to the model that uses it, and the source uses window sizes that grow across the layers in its language-modeling experiments and a fixed window of 512 in its pretraining (Sections 4.1 and 5). The two sets of projections, one for each kind of attention, are part of the pattern itself (Section 3.1). The global tokens are tokens of the input that the task selects: the `[CLS]` token for classification, the question tokens and the answer candidates for question answering.

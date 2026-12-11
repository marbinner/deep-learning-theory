---
type: definition
kind: object
family: token-mixer
summary: "Attention in which each position attends only to a fixed-size window of nearby positions, so the cost grows linearly with the sequence length."
axis: architecture
source: "[[beltagy2020longformer]]"
locator: "Section 3.1, Sliding Window; Appendix B"
mechanism: softmax-attention
cost-in-length: linear
review: draft
---

**Sliding-window attention** is a [[Scaled dot-product attention|scaled dot-product attention]] layer in which each position attends only to a fixed-size window of nearby positions, and every position outside the window gets weight zero. With window size $\kappa$, a query at position $r$ keeps its score against a key at position $i$ when $|r - i| \le \kappa/2$ and masks it out otherwise, so the layer computes

$$\mathrm{SWA}(Q, C, V) = \operatorname{softmax}\!\left(\frac{QC^\top}{\sqrt{d_{\text{key}}}} + M\right) V, \qquad M_{ri} = \begin{cases} 0, & |r - i| \le \kappa/2, \\ -\infty, & \text{otherwise}, \end{cases}$$

where $Q$, $C$ and $V$ are the queries, keys and values of [[Scaled dot-product attention]] and $M$ is the mask. In the autoregressive mode the window is one-sided and holds the preceding positions only. Each query attends to the keys inside the window, at most $\kappa + 1$ of them, so the computation and the memory of the layer grow as $O(n_{\text{key}} \kappa)$, linear in the sequence length $n_{\text{key}}$ for a fixed $\kappa$; stacking $L$ such layers extends the reach of a position to $L \kappa$ positions of the input.

> [!notation]
> - $\kappa$ — the window size: the width of the window, with $\kappa/2$ positions on each side of a query. The source writes `w`.
> - $M$ — the mask matrix added to the scaled scores: entry $M_{ri}$ is $0$ inside the window and $-\infty$ outside it.
> - $\mathrm{SWA}$ — the sliding-window attention of the three matrices: the map this note defines.

```quote
Given the importance of local context Kovaleva et al. (2019), our attention pattern employs a fixed-size window attention surrounding each token. [...] Given a fixed window size $w$, each token attends to $\frac{1}{2}w$ tokens on each side (Fig. 2(b)). The computation complexity of this pattern is $O(n\times w)$, which scales linearly with input sequence length $n$. In a transformer with $\ell$ layers, the receptive field size at the top layer is $\ell\times w$ (assuming $w$ is fixed for all layers). [...] Our CUDA kernel supports the autoregressive mode where each token attends to a window of previous tokens only.
```

## Remarks

- The source's window is symmetric: each token attends to $w/2$ tokens on each side, which the source calls a window of size $w$. In the autoregressive mode it is one-sided and holds the preceding positions only (Section 3.1 and Appendix B).
- The source's dilated variant leaves gaps of size $d$ between the positions of the window, which raises the receptive field of $L$ layers from $L \kappa$ to $L d \kappa$ without increasing the number of computed scores (Section 3.1).
- The implementation computes only a fixed number of the diagonals of $QC^\top$ rather than the whole matrix, which is what makes the memory grow linearly with the sequence length (Section 3.2).
- **Symbols.** The source writes `w` for the window size, `n` for the sequence length and `\ell` for the number of layers; this note uses $\kappa$, $n_{\text{key}}$ and $L$, because $w$ is the weight vector of a unit in the wiki and $n$ is its number of training examples.
- **What the definition does not fix.** The window is a restriction of the attention scores and does not say how the heads share keys and values, nor what a decoder keeps of the past beyond the window; the source uses multi-headed attention, in which each head computes a different attention score, with one set of projections for the sliding window and one for the global attention, and its implementation disables the memory mechanism (Appendix B).

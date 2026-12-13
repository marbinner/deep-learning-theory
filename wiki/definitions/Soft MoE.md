---
type: definition
kind: object
family: routing
summary: "Soft MoE: a routing rule in which each expert processes weighted mixtures of all the input tokens, so no token is dropped and there is no expert unbalance."
axis: architecture
source: "[[puigcerver2023soft]]"
locator: "Section 2.1, Eqs. (1)–(2)"
routing: soft
top-k:
load-balancing: other
shared-experts:
review: draft
---

**Soft MoE** (soft mixture of experts) is a [[Mixture of experts layer|routing rule]] for a mixture-of-experts layer that never assigns an individual token to an expert. Let $Z \in \mathbb{R}^{T \times d}$ be the matrix whose row $j$ is the representation of token $j$, and let the layer have $E$ experts, each of which processes $P$ slots. The layer forms $EP$ input slots, each a convex combination of all $T$ tokens with weights that depend on both the token and the slot. The dispatch weights are

$$D_{j,i} = \frac{\exp\bigl((Z\Phi)_{j,i}\bigr)}{\sum_{j' \in [T]} \exp\bigl((Z\Phi)_{j',i}\bigr)}, \qquad \tilde Z = D^\top Z,$$

so that column $i$ of $D$ is a softmax over the tokens and row $i$ of $\tilde Z \in \mathbb{R}^{EP \times d}$ is input slot $i$. The slots are divided among the experts in blocks of $P$: expert $k$ processes the slots $i$ with $(k-1)P < i \le kP$, so that

$$\tilde Y_i = g_{\lceil i/P \rceil}\bigl(\tilde Z_i\bigr), \qquad i = 1, \dots, EP.$$

The output tokens are convex combinations of all the output slots, with the combine weights

$$C_{j,i} = \frac{\exp\bigl((Z\Phi)_{j,i}\bigr)}{\sum_{i' \in [EP]} \exp\bigl((Z\Phi)_{j,i'}\bigr)}, \qquad Y = C\tilde Y,$$

where row $j$ of $C$ is a softmax over the slots. Every token therefore contributes to every slot and every output token depends on every expert, so no token is dropped and every expert processes the same number $P$ of slots.

> [!notation]
> - $T$ — the number of tokens in the sequence.
> - $E$ — the number of experts.
> - $P$ — the number of slots that each expert processes.
> - $Z$ — the matrix of token representations, in $\mathbb{R}^{T \times d}$.
> - $\Phi$ — the parameters of the router, in $\mathbb{R}^{d \times EP}$.
> - $D$ — the dispatch weights, in $\mathbb{R}^{T \times EP}$.
> - $C$ — the combine weights, in $\mathbb{R}^{T \times EP}$.
> - $\tilde Z$ — the matrix of input slots, in $\mathbb{R}^{EP \times d}$.
> - $\tilde Y$ — the matrix of output slots, in $\mathbb{R}^{EP \times d}$.
> - $Y$ — the matrix of output tokens, in $\mathbb{R}^{T \times d}$.
> - $g_k$ — the expert function of expert $k$, from $\mathbb{R}^d$ to $\mathbb{R}^d$.

```quote
In particular, the input slots $\tilde{\mathbf{X}}\in\mathbb{R}^{(n\cdot p)\times d}$ are the result of convex combinations of all the $m$ input tokens, $\mathbf{X}$:

$$\begin{gathered}\mathbf{D}_{ij}=\frac{\exp((\mathbf{X}\mathbf{\Phi})_{ij})}{\sum_{i^{\prime}=1}^{m}\exp((\mathbf{X}\mathbf{\Phi})_{i^{\prime}j})},\qquad\tilde{\mathbf{X}}=\mathbf{D}^{\top}\mathbf{X}.\end{gathered}$$

(1)

Notice that $\mathbf{D}$, which we call the dispatch weights, is simply the result of applying a softmax over the columns of $\mathbf{X}\mathbf{\Phi}$.
Then, as mentioned above, the corresponding expert function is applied on each slot (i.e. on rows of $\tilde{\mathbf{X}}$) to obtain the output slots:
$\tilde{\mathbf{Y}}_{i}=f_{\left\lfloor{i/p}\right\rfloor}(\tilde{\mathbf{X}}_{i})$.

Finally, the output tokens $\mathbf{Y}$ are computed as a convex combination of all ($n\cdot p$) output slots, $\tilde{\mathbf{Y}}$, whose weights are computed similarly as before:

$$\begin{gathered}\mathbf{C}_{ij}=\frac{\exp((\mathbf{X}\mathbf{\Phi})_{ij})}{\sum_{j^{\prime}=1}^{n\cdot p}\exp((\mathbf{X}\mathbf{\Phi})_{ij^{\prime}})},\qquad\mathbf{Y}=\mathbf{C}\tilde{\mathbf{Y}}.\end{gathered}$$

(2)

We refer to $\mathbf{C}$ as the combine weights, and it is the result of applying a softmax over the rows of $\mathbf{X}\mathbf{\Phi}$.
```

## Remarks

- The source writes the number of tokens as `m`, the number of experts as `n`, the number of slots per expert as `p`, the token representations as `X` and the router parameters as `Φ`. This note writes $T$, $E$, $P$, $Z$ and $\Phi$, because $m$ is the width, $n$ the number of training examples and $X$ the matrix of training inputs in this wiki. The source numbers the slots from `0` and writes the expert function of slot `i` as `f_{⌊i/p⌋}`; this note numbers them from $1$, so that slot $i$ is processed by $g_{\lceil i/P \rceil}$.
- The slots are allocated to the experts in blocks of $P$: expert $k$ takes the slots $(k-1)P+1$ to $kP$ (Section 2.1, Eq. (1), and Algorithm 1). The caption of Figure 2 describes the allocation as round-robin, which does not agree with Eq. (1).
- The number of slots $EP$ is a multiple of the number of experts, it is the number of slots rather than the number of experts that sets the cost of the layer, and it must be at least the number of experts (Sections 2.2 and 2.3).
- One slot per expert tends to be the optimal choice, and at each number of slots per token the best model is the one with the most experts (Sections 3.5 and 6); more slots per expert raise performance only a little, at a much higher cost (Appendix C).
- In the implementation of the source the logits are computed from L2-normalized token representations and L2-normalized router parameters, the second multiplied by a trainable scalar, because layer-normalized inputs make the softmax over the slots approach a one-hot vector as the dimension $d$ grows (Section 2.3 and Appendix E).
- The layer is not sparse in the sense of applying an expert to individual tokens: every slot mixes all the tokens and every token depends on all the slots and experts, so every token fractionally activates all the parameters of the layer (Section 2.2).
- The source states that Soft MoE is difficult to use in autoregressive decoders, since causality between past and future tokens has to be preserved during training, although causal masks could be used with care (Section 6).

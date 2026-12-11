---
type: definition
kind: object
family: token-mixer
summary: "The retention mechanism of RetNet, with parallel, recurrent and chunked forms."
axis: architecture
source: "[[sun2023retentive]]"
locator: "Section 2.1, Eqs. (5)-(7); Section 2.2, Eq. (8)"
mechanism: linear-attention
cost-in-length: linear
state: fixed
key-value-sharing: none
review: draft
---

A **retention** layer acts on one head of a sequence of tokens. The token vectors, packed as the rows of $Z \in \mathbb{R}^{N \times d_{\text{model}}}$, are mapped by learned matrices to the queries $Q$, the keys $C$ and the values $V$ of the head, the queries and keys are multiplied by a fixed complex positional factor at their position, and the layer returns the causal, exponentially damped, unnormalized weighted sum of the values,

$$Q = (Z G^{\mathrm{q}}) \odot \Phi, \qquad C = (Z G^{\mathrm{k}}) \odot \overline{\Phi}, \qquad V = Z G^{\mathrm{v}},$$

$$\mathrm{Retention}(Z) = (Q C^\top \odot \Gamma)\, V, \qquad \Phi_i = \mathrm{e}^{\mathrm{i} i \omega}, \qquad \Gamma_{ij} = \begin{cases} \gamma^{\,i-j} & i \geq j, \\ 0 & i < j, \end{cases}$$

and the same map written as a recurrence over the state $U_i$ of the head, which has the size of one outer product of a key with a value and so does not grow with the sequence,

$$U_i = \gamma U_{i-1} + C_i^\top V_i, \qquad \mathrm{Retention}(Z_i) = Q_i U_i.$$

A third, chunkwise form computes the same map within chunks of length $u$ in parallel and across chunks by the recurrence, and gives linear cost in the length of the sequence for long sequences. A layer of the network stacks $h$ such heads, each with its own projections and its own decay $\gamma$; the decays are fixed constants, $1 - 2^{-5-i}$ for the head with index $i$, not learned, and the heads are gathered by a gated multi-scale retention layer with a per-head GroupNorm and a swish gate. Retention removes the softmax of [[Scaled dot-product attention|attention]], and the source sets it apart from kernelized [[Linear attention model (definition)|linear attention]], which it says approximates the softmax with kernels and struggles to encode position (Section 2.4); the weight it puts on a past token is the product of the key–query inner product with the exponential decay $\gamma^{\,i-j}$ of the distance, and its derivation the source ties to xPos.

> [!notation]
> - $Z$ — the input of the retention layer: the token vectors of the sequence packed as rows, in $\mathbb{R}^{N \times d_{\text{model}}}$. The source writes `X`.
> - $N$ — the number of tokens of the sequence. The source writes `|x|`.
> - $d_{\text{model}}$ — the dimension of the token vectors that the layer acts on. The source writes `d_model`.
> - $d_{\text{head}}$ — the dimension of a query, a key, a value and of the state of one head. The source writes `d`.
> - $G$ — the learned projections of the layer: $G^{\mathrm{q}}$, $G^{\mathrm{k}}$ and $G^{\mathrm{v}}$ map the token vectors to the queries, the keys and the values of one head, in $\mathbb{R}^{d_{\text{model}} \times d_{\text{head}}}$. The source writes `W_Q`, `W_K`, `W_V`.
> - $h$ — the number of heads of one layer, $d_{\text{model}} / d_{\text{head}}$.
> - $A$ — the learned state matrix of the general linear recurrence of Eq. (1), in $\mathbb{R}^{d_{\text{head}} \times d_{\text{head}}}$. The source writes `A`.
> - $\Lambda$ — the eigenvector matrix that diagonalizes $A$ in the derivation of the mechanism, $A = \Lambda(\gamma \mathrm{e}^{\mathrm{i}\omega})\Lambda^{-1}$. The source writes `\Lambda`.
> - $\gamma$ — the decay of one head: the weight by which the state shrinks at each step, and the factor of the weight of a token at distance $i - j$. It is fixed: Eq. (8) sets it to $1 - 2^{-5-i}$ for the head with index $i$, and the experiments set it to $1$ minus a factor spaced evenly in log scale between $1/32$ and $1/512$ across the heads (Section 3.1).
> - $\omega$ — the frequency vector of the positional factors, one frequency per coordinate of a query and of a key. The source writes `\theta`.
> - $\Phi_i$ — the positional factor of position $i$: the complex number $\mathrm{e}^{\mathrm{i} i \omega}$. The source writes `Θ` for the sequence of these factors, and `$\overline{\Theta}$` for their conjugates.
> - $\overline{\Phi}$ — the complex conjugate of the positional factors $\Phi$.
> - $\Gamma$ — the decay matrix: entry $(i, j)$ is the decay $\gamma^{\,i-j}$ for $i \geq j$ and $0$ for $i < j$, so it combines the causal mask and the exponential decay as one matrix. The source writes `D`.
> - $U_i$ — the state of the recurrence after token $i$: a matrix of the size of one outer product of a key with a value. The source writes `S_n`, with the position as `n`; this note writes the state $U$, because $S$ is the wiki's training sample and $M$ the state of [[DeltaNet]] and of the [[Linear attention model (definition)|linear attention layer]].
> - $u$ — the chunk length of the chunkwise form. The source writes `B`.
> - $\mathrm{Retention}$ — the map this note defines: the retention mechanism of one head.

```quote
In this section, we introduce the retention mechanism that has a dual form of recurrence and parallelism. So we can train the models in a parallel way while recurrently conducting inference. [...] where $\overline{\Theta}$ is the complex conjugate of $\Theta$, and $D\in\mathbb{R}^{|x|\times|x|}$ combines causal masking and exponential decay along relative distance as one matrix. [...] The heads use different parameter matrices $W_{Q},W_{K},W_{V}\in\mathbb{R}^{d\times d}$. Moreover, multi-scale retention (MSR) assigns different $\gamma$ for each head. For simplicity, we set $\gamma$ identical among different layers and keep them fixed. [...] Notice that the heads use multiple $\gamma$ scales, which results in different variance statistics. So we normalize the head outputs separately.
```

## Remarks

- The source derives the mechanism from the linear recurrence $U_i = A U_{i-1} + C_i^\top V_i$ with output $Q_i U_i$ (Eq. (1)), where $A$ is a learned $d_{\text{head}} \times d_{\text{head}}$ matrix; it diagonalizes $A = \Lambda(\gamma \mathrm{e}^{\mathrm{i}\omega})\Lambda^{-1}$, absorbs $\Lambda$ into the projections, and simplifies $\gamma$ to a scalar (Eqs. (2)–(4)); the parallel form of Eq. (5) and the recurrent form of Eq. (6) are the two writings of the same map, and Eq. (7) the chunkwise one.
- The positional structure is xPos: the query and the key of Eq. (3), $Q_i(\gamma \mathrm{e}^{\mathrm{i}\omega})^i$ and $C_j(\gamma \mathrm{e}^{\mathrm{i}\omega})^{-j}$, are "known as xPos", and the source says the derivation aligns with xPos and RoPE (Section 2.4). Retention is not xPos itself: it keeps the decay factor $\gamma^{\,i-j}$ and multiplies the conjugate key in Eq. (4).
- The multi-scale retention layer of the network stacks the heads: the decay of head $i$ is $\gamma_i = 1 - 2^{-5-i}$ for $i = 0, \dots, h-1$ (Eq. (8)), each head a retention with its own $\gamma$, the heads normalized per head with a GroupNorm and gated by a swish gate. In the experiments $\gamma$ is instead set to $1$ minus a factor spaced evenly in log scale between $1/32$ and $1/512$ across the heads, kept identical among the model sizes (Section 3.1).
- In the experiments the head dimension is $256$ for the queries and keys and $512$ for the values (Section 3.1); the widened value is projected back by the output matrix $G^{\mathrm{out}}$. The heads of the layer use different projection matrices, so no head shares a key or a value with another.
- The source gives three normalization factors on the retention scores (Section 2.2): the $1/\sqrt{d_{\text{head}}}$ scaling of $Q C^\top$, the normalization of $\Gamma$ by the square root of the sum of its row, and the normalization of the scores by the largest row sum in absolute value (clipped below by $1$); because the GroupNorm is scale-invariant, they leave the output unchanged and stabilize the numerics.
- Cost: the parallel and chunkwise forms are used in training and the recurrent form in inference, which costs $O(1)$ per step in memory and computation, with a state of fixed size; the source reports linear memory complexity for long sequences from the chunkwise form (Section 2.4, Table 1). The cost of one parallel step in the length is not stated as a formula: the parallel form computes an $N \times N$ score matrix, as attention does.
- The linter's `mechanism` values do not separate "softmax-free attention with a fixed decay" from kernelized [[Linear attention model (definition)|linear attention]], and the source sets retention apart from linear attention, which it says approximates the softmax with kernels and struggles to encode position (Section 2.4). `linear-attention` is the closest of the available values; `recurrent` would leave out the parallel form, which is one of the three the mechanism has.
- The property values of this note read: `cost-in-length: linear` from the linear memory complexity of the chunkwise form and the $O(1)$ inference of the recurrent form (Sections 2.3, 2.4); `state: fixed` from the state $U_i$ of the recurrence, whose size does not grow with the sequence; `key-value-sharing: none` from the heads using different parameter matrices (Section 2.2). The paper has no table row for this mechanism under a value name, so the values are read from those passages.
- The source writes the input as `X`, its length as `|x|`, the head dimension as `d`, the projections as `W_Q`, `W_K`, `W_V`, the positional factors as `\Theta` and `\overline{\Theta}`, the frequency as `\theta`, the decay matrix as `D`, the state as `S_n`, the chunk length as `B`, and the number of heads as `h`; this note writes them as $Z$, $N$, $d_{\text{head}}$, $G^{\mathrm{q}}$, $G^{\mathrm{k}}$, $G^{\mathrm{v}}$, $\Phi$ and $\overline{\Phi}$, $\omega$, $\Gamma$, $U_i$, $u$ and $h$, because the wiki's notation reserves $X$ for the matrix of training inputs, $d$ for the input dimension, $W^{(l)}$ for the weight of layer $l$, $S$ for the training sample and $B$ for the batch size.
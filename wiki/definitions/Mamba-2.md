---
type: definition
kind: object
family: token-mixer
variant-of: "[[Mamba]]"
summary: "The selective state-space model of Dao and Gu whose state transition in each head is a scalar multiple of the identity, the core layer of the Mamba-2 architecture."
axis: architecture
source: "[[dao2024transformers]]"
locator: "Sections 2.4 and 5.1"
mechanism: state-space
cost-in-length: linear
state: fixed
review: draft
---

**Mamba-2** is the architecture of [[dao2024transformers|Dao and Gu]] whose core layer, the **state space dual** (SSD) layer, is a selective state-space model in which the state transition of each head is a scalar multiple of the identity. On a sequence of token vectors $u_1, \dots, u_T$ in $\mathbb{R}^P$, one head holds a state $s_i \in \mathbb{R}^{N \times P}$, starting from $s_0 = 0$, and updates it at position $i$ as

$$s_i = a_i s_{i-1} + c_i u_i^\top, \qquad z_i = s_i^\top q_i,$$

where $a_i \in [0, 1]$ is an input-dependent scalar decay, $c_i$ and $q_i$ are the input and output projections of the token in $\mathbb{R}^N$, and $z_i \in \mathbb{R}^P$ is the output of the head. Unrolling the recurrence gives the same map as a masked attention without the softmax: with

$$M_{ji} = a_{j:i}\, q_j^\top c_i \quad (j \ge i), \qquad M_{ji} = 0 \quad (j < i),$$

where $a_{j:i} = a_j a_{j-1} \cdots a_{i+1}$ is the product of the decays from position $i+1$ to $j$, the outputs of the sequence are the rows of

$$M U = \bigl(D \circ (Q C^\top)\bigr) U,$$

with $Q$, $C$ and $U$ the $T \times N$, $T \times N$ and $T \times P$ matrices whose rows are $q_j^\top$, $c_j^\top$ and $u_j^\top$, and $D$ the $T \times T$ mask with $D_{ji} = a_{j:i}$ for $j \ge i$ and $0$ otherwise.

> [!notation]
> - $T$ — the length of the sequence.
> - $N$ — the state size of one head: the dimension of its state, which the source also calls the state expansion factor.
> - $P$ — the head dimension: the dimension of the token vector that one head acts on.
> - $u_i$ — the token vector at position $i$, in $\mathbb{R}^P$.
> - $s_i$ — the state of one head after position $i$, in $\mathbb{R}^{N \times P}$; the source writes `h_t`.
> - $a_i$ — the scalar decay of one head at position $i$, in $[0,1]$; $a_{j:i}$ is the product $a_j a_{j-1} \cdots a_{i+1}$, and the source writes `A_t` for the matrix $a_i I_N$.
> - $c_i$ — the input projection of position $i$ in one head, in $\mathbb{R}^N$; the source writes `B_t`.
> - $q_i$ — the output projection of position $i$ in one head, in $\mathbb{R}^N$; the source writes `C_t`.
> - $z_i$ — the output of one head at position $i$, in $\mathbb{R}^P$; the source writes `y_t`.
> - $M$ — the $T \times T$ matrix of the layer: $M_{ji} = a_{j:i} q_j^\top c_i$ for $j \ge i$ and $0$ otherwise.
> - $D$ — the $T \times T$ lower-triangular mask with $D_{ji} = a_{j:i}$ for $j \ge i$ and $0$ otherwise; the source writes `L`.
> - $Q$ — the $T \times N$ matrix whose rows are $q_j^\top$.
> - $C$ — the $T \times N$ matrix whose rows are $c_j^\top$.
> - $U$ — the $T \times P$ matrix whose rows are $u_j^\top$.

```quote
The state space dual (SSD) layer can be defined as a special case of the selective SSM (2). The standard computation of an SSM as a recurrence (or parallel scan) can be applied, which has linear complexity in sequence length. Compared to the version used in Mamba, SSD has two minor differences: [...] The structure on $A$ is further simplified from diagonal to scalar times identity structure. Each $A_{t}$ can also be identified with just a scalar in this case. [...] We use a larger head dimension $\mathtt{P}$, compared to $\mathtt{P}=1$ used in Mamba. Typically $\mathtt{P}=\{64,128\}$ is chosen which is similar to conventions for modern Transformers. [...] The dual form of SSD is a quadratic computation closely related to attention, defined as [...] where $a_{i}$ are input-dependent scalars bounded in $[0,1]$.
```

## Remarks

- **The block.** The Mamba-2 block produces the decays, the input and the two projections of the state space with a single projection at the beginning of the block, in place of the sequential projections of [[Mamba]], and adds a normalization layer, such as LayerNorm, GroupNorm or RMSNorm, before the final output projection (Section 7.1). The source's `B` and `C` projections of the state space have one head shared across the heads of the input, the pattern the source calls multi-value attention (Section 7.2, Proposition 7.2); the tensor-parallel implementation of Section 8.1 uses GroupNorm for the added normalization. The block keeps the depthwise convolution and the multiplicative gate of [[Mamba]] around the layer (Section 8.1).
- **Cost.** The layer's recurrent computation is linear in the sequence length. When the head dimension equals the state size, the source's algorithm computes it with $O(TN^2)$ training floating-point operations, $O(TN)$ inference operations and $O(N^2)$ inference memory, dominated by matrix multiplications (Theorem 6.1), and it reports that this is 2 to 8 times faster than the optimized selective scan of Mamba (Section 9.3).
- **What the layer gives up.** The scalar-identity structure on the transition is more restrictive than the diagonal structure of [[Mamba]]; the source says that it trades expressivity for hardware efficiency and ease of implementation (Section 10.1).
- **Symbols.** The source writes `A_t`, `B_t`, `C_t`, `X`, `Y` and `L`; this note writes them as $a_i$, $c_i$, $q_i$, $u_i$, $z_i$ and $D$. The decay is $a_i$ because the source's `A_t` is the matrix $a_i I_N$; the input projection is $c_i$ because $B$ is the batch size; the output projection is $q_i$ because $C$ is the matrix of keys in the wiki's attention notes, while the source's `C` is the query analog; the input and the output are $u_i$ and $z_i$ because $X$ is the matrix of training inputs and $y$ is a label; and the mask is $D$ because $L$ is the depth. It keeps the source's `N`, `P` and `T` as $N$, $P$ and $T$, and writes the state as $s_i$ where the source writes `h_t`.

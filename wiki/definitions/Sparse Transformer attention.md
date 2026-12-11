---
type: definition
kind: object
family: token-mixer
summary: "The factorized sparse attention of the Sparse Transformer, whose heads attend to fixed subsets of the previous positions so that a layer costs the sequence length times its square root."
axis: architecture
source: "[[child2019generating]]"
locator: "Sections 4.2 and 4.3"
mechanism: softmax-attention
cost-in-length: other
state: growing
key-value-sharing: none
review: draft
---

**Sparse Transformer attention** is the factorized self-attention of the Sparse Transformer: a causal attention layer whose output at position $i$ is the [[Scaled dot-product attention]] of the query of position $i$ over the keys and values of a fixed, index-based set $A_i^{(m)}$ of previous positions, with $P$ such heads combined so that every pair $j \le i$ is joined by a path of at most $P+1$ positions. Each head attends to a set of at most order $T^{1/P}$ positions, so the layer costs $O(T\sqrt[P]{T})$; for $P=2$, the case the source studies, the cost is $O(T\sqrt{T})$ in place of the $O(T^2)$ of full causal attention.

The output of head $m$ at position $i$ is

$$u_i^{(m)} = \mathrm{Attention}\bigl(Q_i,\; C_{A_i^{(m)}},\; V_{A_i^{(m)}}\bigr),$$

where $Q_i$ is the row of $Q$ for position $i$ and $C_{A_i^{(m)}}$ and $V_{A_i^{(m)}}$ are the keys and the values of the positions in $A_i^{(m)}$. For $P=2$, with a stride $k$ close to $\sqrt{T}$, the **strided** pattern takes

$$A_i^{(1)} = \{\max(0, i-k), \dots, i\}, \qquad A_i^{(2)} = \{j \le i : (i-j) \bmod k = 0\},$$

and the **fixed** pattern takes

$$A_i^{(1)} = \{j \le i : \lfloor j/k \rfloor = \lfloor i/k \rfloor\}, \qquad A_i^{(2)} = \{j \le i : j \bmod k \in \{k-s, \dots, k-1, 0\}\},$$

with $s$ the number of positions at the end of each block, before its boundary, that the second head summarizes, and residue $0$ the first position of the next block. The strided pattern suits data whose positions have a periodic structure, such as images; the fixed pattern suits data without one, such as text.

> [!notation]
> - $T$ — the length of the sequence. The source writes `n`.
> - $P$ — the number of factorized attention heads. The source writes `p`.
> - $A_i^{(m)}$ — the set of positions that the output at position $i$ attends to in head $m$; the source writes `A_i^{(m)}`.
> - $u_i^{(m)}$ — the output at position $i$ of head $m$.
> - $s$ — the number of positions at the end of each block, before its boundary, that the fixed pattern's second head summarizes. The source writes `c`.

```quote
Factorized self-attention instead has $p$ separate attention heads, where the $m$th head defines a subset of the indices $A_{i}^{(m)}\subset\{j:j\leq i\}$ and lets $S_{i}=A_{i}^{(m)}$. We are chiefly interested in efficient choices for the subset $A$, where $|A_{i}^{(m)}|\propto\sqrt[p]{n}$. [...] Additionally, for the time being we consider valid choices of $A$, where all input positions are connected to all future output positions across the $p$ steps of attention. [...] For every $j\leq i$ pair, we set every $A$ such that $i$ can attend to $j$ through a path of locations with maximum length $p+1$. [...] These two criteria allow us keep the ability of Transformers to propagate signals from arbitrary input positions to arbitrary output positions in a constant number of steps, while reducing the total effective computation to $O(n\sqrt[p]{n})$.
```

## Remarks

- **How the heads are combined.** The source gives three ways to build a layer from the patterns: one attention type per residual block, interleaved sequentially or at a ratio chosen as a hyperparameter; a merged head over the union of the patterns, which costs more by a constant factor; or [[Multi-head attention]], with the patterns separate, merged, or interleaved over the heads (Section 5.1, Equations 6 to 8). For very long sequences, where attention dominates the computation, it runs the heads one at a time and sequentially.
- **The fixed pattern.** The source writes its second head as the set of positions whose index modulo the stride falls in the range `{t,t+1,...,l}` with `t=l-c`; the range ends at the boundary position, whose residue is $0$, so this note writes the residues as $\{k-s, \dots, k-1, 0\}$. The source's example takes a stride of 128 and `c=8` and says that positions greater than 128 attend to positions 120-128, and it found `c` in $\{8, 16, 32\}$ for strides `l` in $\{128, 256\}$ to work well (Section 4.3).
- **Symbols.** The source writes the sequence length as `n`, the number of factorized heads as `p`, the stride as `l` and the number of summarized positions as `c`. This note writes $T$, $P$, $k$ and $s$, because $n$ is the number of samples, $p$ the number of parameters and $l$ the layer index in this wiki, and $C$ is a matrix of keys in [[Scaled dot-product attention]]. The source writes the keys and values of a head as `K_{S_i}` and `V_{S_i}`.
- **What is kept of the past.** The sets $A_i^{(m)}$ are subsets of all previous positions, and the source describes no truncation of the past; it does not discuss the decoding state or its memory. Read as a definition of what the layer needs at generation, this makes the state grow with the sequence length: the keys and values of the positions that a later pattern reaches are needed, and their number rises with $T$. The catalogue value `state: growing` records that reading of the definition, not a statement of the paper.
- **Cost.** The source states $O(T\sqrt[P]{T})$ for $P$ factorized heads and $O(T\sqrt{T})$ for $P=2$ (Abstract and Section 4.2), and says that the fixed pattern costs the source's `c` times more than the strided one, a constant factor (Section 4.3).

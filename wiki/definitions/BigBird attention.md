---
type: definition
kind: object
family: token-mixer
summary: "Sparse attention whose queries attend to a sliding window, a set of random keys and a set of global tokens, so that the cost grows linearly with the sequence length."
axis: architecture
source: "[[zaheer2020bigbird]]"
locator: "Section 2"
mechanism: softmax-attention
cost-in-length: linear
state: growing
key-value-sharing: none
review: draft
---

A **BigBird attention** layer is a [[Multi-head attention]] layer whose queries attend to a sparse set of keys: a sliding window, a set of random keys and a set of global tokens. For a query at position $i \notin G$, the set of positions it attends to is

$$N(i) = \mathcal{R}(i) \cup \{\, j : |i - j| \le \kappa/2 \,\} \cup G,$$

where $\mathcal{R}(i)$ holds $\rho$ positions drawn at random, the window holds the positions within distance $\kappa/2$ of $i$, and $G$ holds $g$ global positions that attend to the whole sequence and to which every position attends. A query at a global position $i \in G$ attends to every position, $N(i) = [n_{\text{key}}]$. Every head adds the mask

$$M_{ij} = \begin{cases} 0, & j \in N(i), \\ -\infty, & \text{otherwise} \end{cases}$$

to its scaled scores, so that the head computes $\operatorname{softmax}(QC^\top/\sqrt{d_{\text{key}}} + M)\,V$ with the queries $Q$, keys $C$ and values $V$ of [[Scaled dot-product attention]]. Each query outside $G$ attends to at most $\rho + \kappa + g + 1$ keys, and a query in $G$ attends to all $n_{\text{key}}$ keys; a layer computes $O(n_{\text{key}}(\rho + \kappa + g))$ inner products, linear in the sequence length $n_{\text{key}}$ when the three counts are fixed. The global positions are either existing tokens made global (the internal-transformer construction) or $g$ extra tokens added to the sequence (the extended-transformer construction).

> [!notation]
> - $N(i)$ — the set of positions that the query at position $i$ attends to.
> - $\mathcal{R}(i)$ — the set of positions that the query at position $i$ draws at random.
> - $G$ — the set of positions of the global tokens.
> - $\rho$ — the number of random positions each query draws. The source writes `r`.
> - $\kappa$ — the width of the sliding window: the query and $\kappa/2$ positions on each side, so $\kappa + 1$ positions in all. The source writes `w`.
> - $g$ — the number of global tokens.
> - $M$ — the mask added to the scaled scores: entry $M_{ij}$ is $0$ when the query at position $i$ attends to position $j$ and $-\infty$ otherwise.

```quote
In summary, to capture these local structures in the context, in BigBird, we define a sliding window attention, so that during self attention of width $w$, query at location $i$ attends from $i-w/2$ to $i+w/2$ keys. [...] BigBird-itc: In internal transformer construction (itc), we make some existing tokens “global”, which attend over the entire sequence. Concretely, we choose a subset $G$ of indices (with $g:=|G|$), such that $A(i,:)=1$ and $A(:,i)=1$ for all $i\in G$. [...] The final attention mechanism for BigBird (Fig. 1(d)) has all three of these properties: queries attend to $r$ random keys, each query attends to $w/2$ tokens to the left of its location and $w/2$ to the right of its location and they contain $g$ global tokens (The global tokens can be from existing tokens or extra added tokens).
```

## Remarks

- **The source's form.** The source writes the layer as the input plus a sum over heads of the scored values, over a directed graph whose arcs are the pairs of positions that the mask keeps (Eq. (AT)). This note keeps the mask and the set $N(i)$, which is what makes the attention BigBird, and leaves the residual connection and the head structure to [[Multi-head attention]].
- **The scoring function.** The source allows its scoring function, written `\sigma`, to be a softmax or a hardmax (Eq. (AT) and Appendix A.1); this note writes the softmax, the scoring function of the original transformer that the sparse layer replaces (Section 3.2), which is why the catalogue records the mechanism as softmax attention.
- **Two ways to make a token global.** In the internal-transformer construction, existing tokens are made global; in the extended-transformer construction, extra tokens are added to the sequence, and the source reports that the extended construction performs best in its masked-language-model pretraining (Section 4).
- **The implementation works on blocks.** To make the pattern efficient on hardware, the source splits the sequence into blocks of a fixed size and defines the three parts on the block matrix: each query block attends to a fixed number of random key blocks, window key blocks and global key blocks, so that the computation becomes a dense multiplication of the query blocks with a compact key tensor (Appendix D).
- **What the definition does not fix.** The definition is a pattern on the keys that a query attends to, and holds for any number of random keys $\rho$, window width $\kappa$ and number of global tokens $g$; the number of heads and the projections belong to [[Multi-head attention]]. The source gives the block length, the numbers of global and random tokens and the window length as settings of its experiments (Appendix E, Table 8).

---
type: definition
kind: object
family: token-mixer
summary: "The attention of the Reformer, which restricts each query to the keys that fall in the same bucket of a locality-sensitive hash, so the cost grows as the sequence length times its logarithm."
axis: architecture
source: "[[kitanov2020reformer]]"
locator: "Section 2"
mechanism: softmax-attention
cost-in-length: log-linear
state: growing
key-value-sharing: none
built-from: "[[Multi-head attention]]"
review: draft
---

An **LSH attention** layer is the attention of [[kitanov2020reformer]]: a [[Multi-head attention]] layer in which each query scores only the keys that fall in the same bucket of a locality-sensitive hash, so that the cost of the layer grows with the length of the sequence times its logarithm rather than with its square, as the source's abstract and introduction state. The source keeps the multi-head mechanism intact: it starts from two tensors $Q = K$ and $V$ of the token vectors — the queries and keys from one shared projection and the values from a second, a shared-QK layer of the source — and hashes them with the angular scheme of the source, whose hash of a vector is

$$\mathrm{hash}(x) = \arg\max\bigl([xG,\; -xG]\bigr),$$

the argmax of the concatenation of the projection of $x$ by a fixed random matrix $G$ and its negation. For a query at position $i$, the set of positions it may attend to is the set of positions whose query and key hash to the same value,

$$\mathcal{P}_{i} = \{\, j : \mathrm{hash}(q_{i}) = \mathrm{hash}(c_{j}) \,\},$$

and to keep the buckets even the source sets each key to the unit-norm query of its own position, $c_{j} = q_{j} / \lVert q_{j} \rVert$. For batching, the source sorts the queries by bucket number and, within a bucket, by sequence position, a permutation written $i \mapsto \varrho_{i}$, and lets each chunk of $\mu$ consecutive sorted queries attend to each other and to the chunk one back, the larger set

$$\widetilde{\mathcal{P}}_{i} = \left\{\, j : \left\lfloor \frac{\varrho_{i}}{\mu} \right\rfloor - 1 \le \left\lfloor \frac{\varrho_{j}}{\mu} \right\rfloor \le \left\lfloor \frac{\varrho_{i}}{\mu} \right\rfloor \,\right\},$$

with $\mu$ set in practice to twice the sequence length over the number of buckets, $\mu = 2 n_{\text{key}} / n_{\text{buckets}}$. Each head computes the softmax attention of [[Scaled dot-product attention]] on the keys of $\widetilde{\mathcal{P}}_{i}$,

$$u_{i} = \sum_{j \in \widetilde{\mathcal{P}}_{i}} \exp\!\left( \frac{q_{i} \cdot c_{j}}{\sqrt{d_{\text{key}}}} - z(i) \right) v_{j},$$

with $z(i)$ the softmax normalizer over the set, the scaling of the source's Eq. (3) restored. Several rounds of hashing run in parallel and the sets $\mathcal{P}_{i}$ of the rounds are unioned, which lowers the probability that similar items fall in different buckets. In the Reformer, the causal layer forbids attention into the future and, unlike typical Transformer implementations, also forbids a position from attending to itself, because in a shared-QK formulation the dot product of a query with itself almost always dominates the dot products with positions at other places, except where a token has no other valid attention target. The source's abstract states that locality-sensitive hashing changes the cost of dot-product attention from $O(L^2)$ to $O(L \log L)$, with $L$ the sequence length; the paper gives no derivation that connects this bound to the time of Table 1, which the remark "The cost" below quotes.

> [!notation]
> - $\mathrm{hash}$ — the hash of a vector: $\mathrm{hash}(x)$ is the index of the coordinate of the largest entry of $[xG, -xG]$, the concatenation of the projection of $x$ by $G$ and its negation. The source writes `h(x)`.
> - $G$ — the random matrix of the hash: a fixed matrix of size $d_{\text{key}} \times \beta/2$ whose entries are drawn at random. The source writes `R`.
> - $\beta$ — the number of hash buckets of one round. The source writes `b`.
> - $q_{i}$, $c_{j}$ — the query and the key vectors: the $i$-th row of $Q$ and the $j$-th row of $C$ of [[Scaled dot-product attention]], vectors in $\mathbb{R}^{d_{\text{key}}}$.
> - $\mathcal{P}_{i}$ — the set of positions that the query at position $i$ may attend to: the positions whose key hashes like $q_{i}$.
> - $\widetilde{\mathcal{P}}_{i}$ — the larger set of positions the query at position $i$ attends to for batching: its chunk in the sorted order and the chunk one back.
> - $\varrho_{i}$ — the position of the query at position $i$ in the order sorted by bucket and, within a bucket, by sequence position: the permutation $i \mapsto \varrho_{i}$. The source writes `s_i`.
> - $\mu$ — the chunk length of the batching: the number of consecutive sorted queries that attend to each other and to the chunk one back. The source writes `m`.
> - $n_{\text{buckets}}$ — the number of hash buckets. The source writes `n_buckets`.
> - $u_{i}$ — the output of the attention for the query at position $i$, in $\mathbb{R}^{d_{\text{value}}}$. The source writes `o_i`.
> - $z(i)$ — the softmax normalizer of the query at position $i$: the sum of the exponents of its scores over the set it attends to. The source writes `z(i, \mathcal{P}_{i})` for the set it normalizes over.
> - $v_{j}$ — the value vector of position $j$: the $j$-th row of $V$ of [[Scaled dot-product attention]], in $\mathbb{R}^{d_{\text{value}}}$.
> - $d_{\text{key}}$ — the dimension of a query and of a key: the width of the hashed space. The source writes `d_k`.
> - $\nu_{i,j}$ — the number of hashing rounds in which the key at position $j$ falls in the set $\mathcal{P}_{i}$ of the query at position $i$: the factor the source folds into its mask to avoid double-counting a position that two rounds share (its Eq. (16)). The source writes `N_{i,j}`.

```quote
For one, we replace dot-product attention by one that uses locality-sensitive hashing, changing its complexity from O($L^{2}$) to O($L\log L$), where $L$ is the length of the sequence. [...] Now we turn to LSH attention, which we can think of in terms of restricting the set $\mathcal{P}_{i}$ of target items a query position $i$ can attend to, by only allowing attention within a single hash bucket. [...] We achieve this by employing random projections as follows (see Figure 1). To get $b$ hashes, we first fix a random matrix $R$ of size $[d_{k},b/2]$. We then define $h(x)=\argmax([xR;-xR])$ where $[u;v]$ denotes the concatenation of two vectors. [...] To alleviate these issues, we first ensure that $h(k_{j})=h(q_{j})$ by setting $k_{j}=\frac{q_{j}}{\|q_{j}\|}$. Next, we sort the queries by bucket number and, within each bucket, by sequence position; this defines a permutation where $i\mapsto s_{i}$ after sorting. [...] In practice we set $m=\frac{2l}{n_{buckets}}$ (where $l$ is the sequence length).
```

## Remarks

- **The source's form.** The source writes the layer for one query at a time (its Eq. (2)): $u_{i}$ is the sum of $\exp(q_{i} \cdot c_{j} - z(i, \mathcal{P}_{i}))\, v_{j}$ over the positions $j \in \mathcal{P}_{i} = \{\, j : i \ge j \,\}$, the scaling by $1/\sqrt{d_{\text{key}}}$ left out "for clarity". LSH attention is then this sum with $\mathcal{P}_{i}$ the positions of one hash bucket (its Eq. (4)), computed on the larger sorted set $\widetilde{\mathcal{P}}_{i}$ with a mask that sends every position outside the set to $-\infty$ (its Eq. (3)); the note above writes the scaled form of the same sum. In a multi-round layer the sets $\mathcal{P}_{i}$ of the rounds are unioned (its Eq. (6)) and the output is the sum of the round outputs, each weighted by the ratio of the round's normalizer to the union's (its Eqs. (13)–(14)), with a factor $\nu_{i,j}$, the number of rounds in which position $j$ falls in the query's set, that avoids double-counting a position shared by two rounds (its Eq. (16)).
- **The hash.** The scheme is a known angular LSH scheme, which the source cites to Andoni, Indyk, Laarhoven, Razenshteyn and Schmidt (2015), "Practical and optimal LSH for angular distance": two vectors that are close on the unit sphere share the hash of a random rotation with high probability, and the buckets are of similar size with high probability (Section 2, "Locality sensitive hashing"). The source states no bound on the attention error that the bucketing causes; the requirements it states are that nearby vectors get the same hash with high probability and that hash buckets are of similar size with high probability.
- **The query-key sharing is not a key-value sharing.** The layer shares the projections of the queries and the keys — one linear layer takes the token vectors to both — and keeps the multi-head mechanism intact. That is why the catalogue records `key-value-sharing: none` for this entry: what is shared here is the query and the key projection, and the values keep their own projections.
- **What is kept of the past.** The sets $\widetilde{\mathcal{P}}_{i}$ are subsets of the whole sequence and the source describes no truncation of the past; read as a definition of what the layer needs at generation, the state grows with the sequence length, as in [[Longformer attention]]. The catalogue value `state: growing` records that reading, not a statement of the paper.
- **The cost.** The source's abstract states that locality-sensitive hashing changes the complexity of dot-product attention from $O(L^2)$ to $O(L \log L)$, with $L$ the sequence length; the paper gives no derivation of this bound. Table 1 of the source gives the time of one head as $\max(\texttt{b}\, n_{\mathrm{h}}\, n_{\text{key}}\, d_{\text{key}},\; \texttt{b}\, n_{\mathrm{h}}\, n_{r}\, n_{\text{key}}\, (4 n_{\text{key}}/n_{c})^{2})$, with $\texttt{b}$ the batch size, $n_{\mathrm{h}}$ the number of heads, $n_{r}$ the number of hash repetitions and $n_{c}$ the number of LSH chunks, and the source states no condition under which this cost is $O(n_{\text{key}} \log n_{\text{key}})$. The source reports that on ImageNet-64 the attention becomes more accurate as the number of rounds grows and almost matches the full attention at eight rounds (Section 5, "LSH attention in Transformer", Figure 4), and, as in Table 2, that the number of hashes can be raised at evaluation time to produce more accurate results.
- **The causal mask.** In the Reformer, a causal layer forbids a position from attending to itself, except where a token has no other valid attention target: in a shared-QK formulation the dot product of a query with itself almost always dominates the dot products with other positions (Section 2, "Causal masking for shared-QK attention"). The first token of a sequence attends only to itself, because no prior context is available (Appendix A).
- **The source's symbols.** The source writes the random matrix `R`, the number of hashes per round `b`, the chunk length `m`, the sorted position `s_i` and the hash `h`; this note writes them $G$, $\beta$, $\mu$, $\varrho_{i}$ and $\mathrm{hash}$, because `R` is the risk, `b` a bias vector, `m` a width, `s` a threshold or a state and `h` a representation elsewhere in this wiki. It writes the keys `K` and the query's output `o`; this note writes the keys $C$ and the output $u_{i}$, because `K` is a kernel and `o` an order of growth in this wiki. The sequence length it writes `l` and, in the abstract, `L`; this note writes it $n_{\text{key}}$, as [[BigBird attention]], [[Longformer attention]] and [[Linformer attention]] do.
---
type: definition
kind: object
family: routing
summary: "Each token of a sequence is sent to one expert feed-forward layer chosen by a hash function fixed before training, so the routing has no parameters and needs no balancing term."
axis: architecture
source: "[[roller2021hash]]"
locator: "Section 3, Eq. (4)"
routing: hash
top-k: 1
load-balancing: none
shared-experts: no
review: draft
---

**Hash routing** sends each token of a sequence to a single expert by a hash fixed before training: in a [[Position-wise feed-forward network|feed-forward]] mixture of experts at layer $l$, the token $s_\tau$ of a sequence of length $T$ is computed as

$$z_\tau^{(l)} = \mathrm{Ex}^{(l)}_{u_\tau}\bigl(\bar{z}_\tau^{(l)}\bigr), \qquad u_\tau = \operatorname{hash}(s_\tau), \qquad \tau = 1, \dots, T,$$

where the hidden state $\bar{z}_\tau^{(l)}$ enters the expert but not the routing: the map $\operatorname{hash}$ is a lookup table chosen before training — every token to a fixed random expert, or the most frequent tokens greedily to the emptiest buckets so that the load is balanced — so the routing has no trainable parameters, no assignment algorithm and no term in the objective, and only one expert per token is computed.

```quote
We instead advocate for a fixed mapping to experts. Namely, by hashing the tokens into a fixed number of buckets, each bucket corresponding to an expert: $$\mathbf{h}_{t}^{l}=\mbox{FFN}_{\mbox{hash}(x_{t})}(\bar{\mathbf{h}}_{t}^{l}),~~~~t=1,\dots,T.$$ (4) While the FFN still takes the hidden state $\bar{\mathbf{h}}_{t}^{l}$ as input, our routing function uses the original input token $x_{t}$ rather than the hidden state, see Figure 1 for a graphical depiction. We are free to choose from various possible hash functions, which we will consider below. However, for training purposes, the hash function is fixed in advance, and in this way, our routing mechanism requires no training and has no adjustable parameters.
```

> [!notation]
> - $s_\tau$ — the input token at position $\tau$ of the sequence.
> - $\tau$, $T$ — the position in the sequence, from $1$ to its length $T$.
> - $\operatorname{hash}$ — the hash function that maps a token to one of the expert feed-forward networks; fixed before training.
> - $u_\tau$ — the index of the expert that token $\tau$ is routed to: $u_\tau = \operatorname{hash}(s_\tau)$.
> - $\mathrm{Ex}^{(l)}_k$ — the $k$-th expert of layer $l$: one [[Position-wise feed-forward network|feed-forward network]].
> - $z_\tau^{(l)}$, $\bar{z}_\tau^{(l)}$ — the output of layer $l$ at position $\tau$, and the input the layer's feed-forward network receives there.

## Remarks

- The hash decides the assignment, pre-computed before training: the Random Hash fixes every token to a random expert at initialization, and the Balanced assignment builds the lookup table from the training data distribution before training, greedily assigning the most frequent tokens to the emptiest buckets. Unlike the learned routers of [[Switch routing|Switch]] and [[BASE layers|BASE layers]], the hash is never updated. The source contrasts this with routers computed from the hidden state, which change the membership of each expert while the experts train.
- The source also studies what to hash on: hashing the current token performs best; bigrams, the previous token and the sequence position do worse, and clustering similar tokens to the same expert (k-means over token embeddings) is clearly worse than a random hash, while dispersing tokens within a cluster restores performance. An oracle hash on the true next token is an upper baseline: it "checks how powerful routing decisions can be in solving a task", and in the experiments it essentially solves the task.
- Stacking several hash functions over the same experts (MultiHash) splits the weight matrices into segments, each selected by its own hash, and improves perplexity at the same parameter count.
- Balance is pursued only by the choice of hash: with a random hash the Zipfian token frequencies leave an imbalanced load. Random and balanced assignment perform similarly in perplexity; the source notes that the balanced table, being more even, may render the model more efficient in distributed training schemes. No balancing loss is used.

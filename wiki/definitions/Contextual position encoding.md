---
type: definition
kind: object
family: positional-encoding
summary: "A positional encoding in which the distance between a query and a key is the sum of gates computed from their content, so positions count words, nouns or sentences rather than tokens."
aliases: [CoPE]
axis: architecture
source: "[[golovneva2024contextual]]"
locator: "Section 4, Eqs. (3)–(6)"
scheme: relative
learned: yes
applied-to: queries-and-keys
about: ["[[Positional encoding]]"]
review: draft
---

**Contextual position encoding (CoPE)** is a [[Positional encoding|positional encoding]] that measures the distance between a query and a key not in tokens but in the units the model chooses to count, by summing the gates it computes from the content of the two over the span between them. For a query at position $i$ and a key at position $j < i$ of a [[Multi-head attention|multi-head attention]] layer, the gate, the contextual position and the attention weight are

$$g_{ij} = \operatorname{sigmoid}(q_i^\top c_j), \qquad \mathrm{pos}_{ij} = \sum_{k=j}^{i} g_{ik}, \qquad a_{ij} = \operatorname{softmax}\bigl(q_i^\top (c_j + e[\mathrm{pos}_{ij}])\bigr),$$

where the gate $g_{ij}$ is close to one when the key is to be counted and close to zero when it is to be ignored. If every gate is one, $\mathrm{pos}_{ij} = i - j + 1$ and the encoding recovers token-based relative positions, so CoPE generalizes relative position encoding. Because the gates are sigmoids, the position is generally not an integer and the learned embedding cannot be a table indexed by it; the encoding interpolates between the learned embeddings of the two nearest integers,

$$e[\mathrm{pos}_{ij}] = (\mathrm{pos}_{ij} - \lfloor \mathrm{pos}_{ij}\rfloor)\, e[\lceil \mathrm{pos}_{ij}\rceil] + (1 - \mathrm{pos}_{ij} + \lfloor \mathrm{pos}_{ij}\rfloor)\, e[\lfloor \mathrm{pos}_{ij}\rfloor],$$

and adds the result to the key vector inside the attention score, as in the formula for $a_{ij}$ above. The gates depend on the query, so each query can measure distance in different units, and each head computes its own gates and positions, so one head can count tokens, another words and another sentences in the same layer; the embeddings $e[\cdot]$ are shared between the heads of a layer. The largest position a pair can reach is the context length $T$, so the source caps the position at a maximum chosen before training, which it writes `p_max`; its WikiText-103 model, trained with $T = 1024$, sets `p_max` to $64$ (Section 5.4).

> [!notation]
> - $q_i$ — the query vector of the token at position $i$ of the sequence, in $\mathbb{R}^{d_{\text{head}}}$. The source writes it `\mathbf{q}_{i}` in bold.
> - $c_j$ — the key vector of the token at position $j$, in $\mathbb{R}^{d_{\text{head}}}$. The source writes it `\mathbf{k}_{j}` in bold; the wiki writes the keys of an attention layer as $C$, because $k$ is an index.
> - $g_{ij}$ — the gate of the pair of the query at position $i$ and the key at position $j$: one when the key is counted in the position of the query, zero when it is ignored.
> - $\mathrm{pos}_{ij}$ — the position of the key at position $j$ from the view of the query at position $i$: the sum of the gates over the span from $j$ to $i$. The source writes it `p_{ij}`; this note writes it $\mathrm{pos}_{ij}$ because $p$ is the number of parameters in the wiki.
> - $e[\mathrm{pos}]$ — the learned embedding of the position $\mathrm{pos}$, in $\mathbb{R}^{d_{\text{head}}}$; $e[u]$ is a parameter for every integer position $u$, and the embedding of a fractional position is interpolated from the two nearest integers.
> - $u$ — an integer position, the argument of the learned embedding $e[u]$.
> - $a_{ij}$ — the attention weight that the query at position $i$ gives the key at position $j$.
> - $d_{\text{head}}$ — the dimension of a query and of a key of one attention head. The source writes it `d_{\text{h}}`.
> - $T$ — the length of the context, in tokens. The source writes it `T`.
> - $\operatorname{sigmoid}$ — the logistic function $x \mapsto 1/(1 + \exp(-x))$, applied entry by entry.

```quote
In CoPE, positions are measured in a context dependent way rather than being a simple token count. The method works by first deciding which tokens should be included when measuring distance using their context vectors. To do that, a gate value is computed for every query $\mathbf{q}_{i}$ and key $\mathbf{k}_{j}$ pair

$$g_{ij}=\sigma(\mathbf{q}_{i}^{\top}\mathbf{k}_{j}),$$

(3)

where $j<i$ and $\sigma$ is the sigmoid function. A gate value of 1 means that the key will be counted in the position measurement, while 0 means it will be ignored. [...] The gates also condition on the query, so each query can have different position measurements if needed. The soft gating function allows differentiation so that the system can be trained with backpropagation.

Next, we compute position values by adding the gate values between the current and the target token

$$p_{ij}=\sum_{k=j}^{i}g_{ik}.$$

(4)

Note that if the gates are always 1, then $p_{ij}=i-j+1$ and we recover token-based relative positions. Thus CoPE can be viewed as a generalization of relative PE.
```

## Remarks

- The source writes the gate with `\sigma`, which this note writes $\operatorname{sigmoid}$ because $\sigma$ is a standard deviation in the wiki; it writes the query and the key in bold, which the wiki does not do, and it writes the position as `p_{ij}`, which is $\mathrm{pos}_{ij}$ here. Its `d_{\text{h}}` is the dimension of a query and a key of one head, the dimension that [[Multi-head attention]] writes $d_{\text{key}}$, and this note writes it $d_{\text{head}}$.
- The source writes the gate for $j<i$ although its position sums the gates from $j$ to the query's own position, so the sum includes the query's own gate; the implementation computes the gates from the masked attention scores, so that a gate is zero for every position the query does not attend to (Appendix B, Listing 1).
- The paper reports that the same keys as the attention are used in the gate by default, and that two variants detach the two: separate keys projected for the gate, which it calls `sep-keys`, and values in place of keys, which it calls `val-gates` (Section 4). It trains with each head and each layer doing its own CoPE, and its ablations report a slightly lower WikiText-103 perplexity for both variants, at extra compute, and little change in perplexity from not sharing the position embeddings across layers (Appendix D, Table 8).
- The source reports that a cap of $16$ positions on a context of $1024$ tokens does not hurt perplexity, and that a version of CoPE whose position term enters as an ALiBi-style bias instead of a learned embedding performs worse, roughly matching absolute position encoding (Appendix D).
- CoPE is measured on toy tasks and on language and code modelling, its largest CoPE model having $123.7$ million parameters (the $124.4$-million-parameter model in Table 5 is the absolute PE baseline); the source states that it did not test models of billions of parameters or the benchmarks used to evaluate them (Appendix E).

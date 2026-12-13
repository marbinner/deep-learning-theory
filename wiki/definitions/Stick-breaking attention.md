---
type: definition
kind: object
family: token-mixer
aliases: [Stick-breaking Attention, Stick-breaking self-attention]
summary: "Attention whose weights are the break points of a stick: a sigmoid of the scaled query-key dot product times the product of the remainders of the tokens between it and the query."
axis: architecture
source: "[[tan2024scaling]]"
locator: "Section 2, Eq. (1); the recency ordering and the sum bound, Section 2"
cost-in-length: quadratic
state: growing
key-value-sharing: none
review: draft
---

A **stick-breaking attention** layer is a [[Scaled dot-product attention]] layer whose weights are not the row-wise softmax of the logits but the break points of a stick: the weight of the token at position $s$ on the query at position $q$ is a break point $\beta_{s,q}$, a logistic sigmoid of the scaled query-key dot product $z_{s,q}$, times the product of the remainders $1 - \beta_{r,q}$ of every position $r$ between $s$ and $q$,

$$A_{s,q} = \beta_{s,q} \prod_{s<r<q} \left(1 - \beta_{r,q}\right) = \operatorname{sigmoid}\!\left(z_{s,q}\right) \prod_{s<r<q} \left(1 - \operatorname{sigmoid}\!\left(z_{r,q}\right)\right), \qquad z_{s,q} = \frac{u_q^\top c_s}{\sqrt{d_{\text{head}}}},$$

and the output of the head at the query is $\hat{o}_q = \sum_{s=1}^{q-1} A_{s,q} v_s$. The weights of a row read as one pass along the stick: each position $r$ takes the fraction $\beta_{r,q}$ of the stick that is left when the process reaches it, and what it leaves is carried on to the positions before it, so a position far back keeps only a small weight unless every position between it and the query left nearly all of its share. The source gives this reading of the mechanism: a high weight $A_{s,q}$ needs every $\beta_{r,q}$ of the positions before $s$ to be low, and any one of them high leaves $A_{s,q}$ low, as a token between $s$ and the query has already been attended to. The weights of a row sum to at most one, $\sum_{s=1}^{q-1} A_{s,q} \leq 1$, so the layer can attend to nothing when every $\beta_{s,q}$ is zero; the source notes this and adds a *remainder bias* that assigns the unallocated weight to a learned per-head embedding (Appendix C). The parameterisation orders the attention towards recent tokens: for two positions with equal logits, the nearer one carries the larger weight, and the source uses this ordering as its reason to train without positional embeddings.

> [!notation]
> - $s$ — a position in the sequence, from $1$ to $q-1$: the position of a key. The source writes `i`.
> - $q$ — a position in the sequence: the position of a query. The source writes `j`.
> - $T$ — the length of the sequence, in tokens. The source writes `L`, which the wiki's notation gives to the depth of a network.
> - $A_{s,q}$ — the attention weight of the token at position $s$ on the query at position $q$. The source writes `${\bm{A}}_{i,j}`.
> - $\beta_{s,q}$ — the break point of the stick at position $s$: the proportion of the stick that is left when the process reaches $s$ and is allocated to it. The source writes `\beta_{i,j}`.
> - $z_{s,q}$ — the scaled dot-product logit of the query at $q$ on the key at $s$. The source writes `z_{i,j}`.
> - $u_q$ — the query of position $q$, in $\mathbb{R}^{d_{\text{head}}}$. The source writes `${\bm{q}}_{j}`.
> - $c_s$ — the key of position $s$. The source writes `${\bm{k}}_{i}`, a letter the wiki uses for an index over units, features or coordinates.
> - $v_s$ — the value of position $s$. The source writes `${\bm{v}}_{i}`.
> - $\hat{o}_q$ — the output of the head at the query of position $q$. The source writes `${\bm{o}}_{j}`.
> - $\operatorname{sigmoid}$ — the logistic sigmoid, $x \mapsto 1/(1 + \mathrm{e}^{-x})$. The source writes `\sigma`, which the wiki's notation gives to a standard deviation.
> - $d_{\text{head}}$ — the dimension of a query, of a key and of a value of one head. The source writes `d_{\mathrm{head}}`.

```quote
For a sequence of $L$ tokens, we have query ${\bm{q}}_{i}\in\mathbb{R}^{d_{\mathrm{head}}}$, key ${\bm{k}}_{i}\in\mathbb{R}^{d_{\mathrm{head}}}$, and value ${\bm{v}}_{i}\in\mathbb{R}^{d_{\mathrm{head}}}$ vectors for $1\leq i\leq L$. Then the attention weight for token at $j$ attending to position $i$ is computed by: [...] Equation 1 is the main difference between our proposal and softmax attention. [...] Consequently, this imposes an ordering on the attention, and we do not use position embeddings with the query and key embeddings. [...] We note that $\sum_{i=1}^{j-1}{\bm{A}}_{i,j}\leq 1$, which allows this attention mechanism to attend to nothing when all $\beta_{i,j}=0$.
```

## Remarks

- The form is the geometric attention of Csordás et al. (2021), which the source names as prior work: each position is assigned its own break point from its own attention score, in contrast to a geometric distribution with one parameter, and the source says both constructions share this (Section 1). The source says it expands on prior work on this attention mechanism, naming Csordás et al. (2021) and Shen et al. (2023) (Section 1), and names as an earlier use the stick-breaking process Shen et al. (2017) used to model language and to show that the model can induce grammatical structure to some extent (Section 1, Section 3); it studies the implications of the replacement at scale.
- The log-space form of Eq. (4) of the source turns the product into a cumulative sum of softplus terms, $A_{s,q} = \exp\!\left(z_{s,q} - \sum_{r=s}^{q-1} \log(1 + \exp(z_{r,q}))\right)$, which the source implements as a Triton kernel adapted from FlashAttention 2, with the memory complexity of the computation $O(L)$ rather than $O(L^2)$ (Section 4, Section 4.1). The forward pass computes from the query towards the start of the sequence, and the backward pass in the opposite direction, with atomic adds for both the gradient of the keys and the gradient of the values (Section 4.1, Algorithms 1 and 2).
- The source reads the mechanism as the output of a single-gate selective state-space model: under a constant query $u_q = \mathbf{1}$ and one head per coordinate, the recurrent state of Eq. (2) of the source, $\hat{o}_{r,q} = (1 - \beta_{r,q}) \hat{o}_{r-1,q} + \beta_{r,q} v_r$, has as its final state $\hat{o}_{q-1,q}$ the sum of Eq. (3), which the source says is equivalent to the first term of Eq. (1); the source writes the value added at each step of Eq. (2) as `${\bm{v}}_j` rather than as the value of the step's position (Section 3). This is an equivalence the source states, not a theorem it proves.
- The source reads the weights as a data-dependent and learnable relative position bias, $b = -\sum_{r=s+1}^{q} \log(1 + \exp(z_{r,q}))$, that depends on the intermediate scores between the two tokens, in contrast to the fixed linear bias of ALiBi (Section 3).
- **Left empty.** The entry leaves `mechanism` empty: the values the catalogue offers are softmax-attention, linear-attention, state-space, recurrent, convolution and hybrid, and stick-breaking attention is none of them — the source names it as an alternative to the softmax-based mechanism — although the source also reads it as equivalent to a selective state-space model under the condition above (Section 3). It leaves `variant-of` empty as well: the source names no earlier entry of the catalogue that the layer changes, although it cites the geometric attention of Csordás et al. (2021) and the stick-breaking attention of Shen et al. (2023) as prior work.
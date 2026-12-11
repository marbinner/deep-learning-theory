---
type: definition
kind: object
family: positional-encoding
summary: "Attention with linear biases: no position embeddings, and to each attention score a fixed negative penalty, proportional to the distance between query and key with a head-specific slope set before training."
axis: architecture
source: "[[press2022train]]"
locator: "Section 3"
scheme: bias
learned: no
applied-to: attention-logits
review: draft
---

**Attention with linear biases (ALiBi)** is a position method that adds no position embeddings at any point in the network: the only change to a [[Multi-head attention|multi-head attention]] layer is that, after the query-key dot product and before the softmax, each score gets a static, non-learned penalty proportional to the distance between its query and its key:

$$\operatorname{softmax}\!\left(q_i C^\top + c_h \cdot [-(i-1), \dots, -2, -1, 0]\right),$$

where $i$ is the position of the query, $C^\top$ holds the keys of the causal prefix $1$ to $i$ (the matrix $C$ of [[Scaled dot-product attention]]), the bias vector runs from $-(i-1)c_h$ for the first key to $0$ for the query itself, and $c_h$ is a head-specific slope fixed before training. The bias is not multiplied by the $1/\sqrt{d_{\text{key}}}$ scaling factor of [[Scaled dot-product attention]]; the rest of the computation is unmodified. In a layer with $h$ heads the slopes form a geometric sequence that starts at $2^{-8/h}$ and has the same value as its ratio: $1/2, 1/4, \dots, 1/256$ for the eight heads of the paper's models. ALiBi has an inductive bias towards recency: it penalizes attention scores between distant query-key pairs, with the penalty increasing as the distance between a key and a query grows, and the different heads increase their penalties at different rates, depending on the slope magnitude (Section 3 of [[press2022train]]).

> [!notation]
> - $q_i$ — the query of the token at position $i$, in $\mathbb{R}^{1 \times d_{\text{key}}}$. The source writes it `q_i` in bold.
> - $c_h$ — the slope of head $h$: fixed before training, not learned, and different for every head. The source writes it `m`, without the head index; its head count it writes `n`, which this wiki gives to the sample size, so the count is written $h$ here as in [[Multi-head attention]].

```quote
When using ALiBi, we do not add position embeddings at any point in the network. The only modification we apply is after the query-key dot product, where we add a static, non-learned bias [...] where scalar $m$ is a head-specific slope fixed before training. [...] The different heads increase their penalties at different rates, depending on the slope magnitude.
```

## Remarks

- The slopes are set once, not tuned per model: for the eight heads of the paper's models they are $2^{-1}$ to $2^{-8}$, for sixteen heads the same sequence geometrically interpolated to start at $2^{-0.5}$, and in general for $h$ heads a geometric sequence that starts at $2^{-8/h}$ with the same value as its ratio (Section 3). The paper tried making the slopes trainable and reports that this did not yield strong extrapolation results (Section 3).
- ALiBi adds position information at every layer, to the keys and queries but not to the values, as the T5 bias and rotary methods do; the paper hypothesizes that this may be beneficial for extrapolation (Section 3). Its effect on what a trained model does with length is the subject of [[A linear distance bias lets a language model extrapolate to longer sequences]].
- In implementation the bias enters through the mask matrix, which grows from $L \times L$ to $h \times L \times L$ because each head has its own slope; the paper reports no runtime penalty and a memory increase of up to 100 MB in some experiments (Section 3).

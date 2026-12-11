---
type: definition
kind: object
family: connection
summary: A residual connection that replaces the fixed sum of earlier layer outputs with softmax attention over depth, with one learned pseudo-query per layer.
axis: architecture
source: "[[kimi2026attention]]"
locator: "Abstract; Section 3, Eqs. (1)-(4); Section 5"
variant-of: "[[Residual connection]]"
built-from: "[[RMSNorm]]"
topology: attention-over-layers
streams: 1
mixing: input-dependent
constraint: "The weights are a softmax over the sources, so they are non-negative and sum to one."
review: draft
---

An **attention residual** is a [[Residual connection|residual connection]] that replaces the fixed sum of earlier layer outputs with attention over depth: the input to a layer is a weighted sum of the token embedding and the outputs of the preceding layers, with weights from a softmax over a learned pseudo-query of that layer and keys normalized by [[RMSNorm|root-mean-square normalization]]; the values that are summed are the token embedding and the layer outputs themselves, unnormalized. With $h_l$ the hidden state entering layer $l$, $h_1$ the token embedding, $g_l$ the transformation applied by layer $l$, $v_0 = h_1$ and $v_i = g_i(h_i)$ for $i \ge 1$,

$$h_l = \sum_{i=0}^{l-1} \alpha_{i\to l}\, v_i, \qquad \alpha_{i\to l} = \frac{\exp\left(q_l^\top \operatorname{RMSNorm}(v_i)\right)}{\sum_{j=0}^{l-1} \exp\left(q_l^\top \operatorname{RMSNorm}(v_j)\right)},$$

where $q_l \in \mathbb{R}^m$ is a learned pseudo-query of layer $l$, one per layer. The normalization inside the score keeps a layer with a large-magnitude output from dominating the weights, and the pseudo-queries are initialized to zero so that the weights start uniform.

```quote
Residual connections [12] with PreNorm [60] are standard in modern LLMs, yet they accumulate all layer outputs with fixed unit weights. This uniform aggregation causes uncontrolled hidden-state growth with depth, progressively diluting each layer’s contribution [27].
We propose Attention Residuals (AttnRes), which replaces this fixed accumulation with $\operatorname{softmax}$ attention over preceding layer outputs, allowing each layer to selectively aggregate earlier representations with learned, input-dependent weights.
```

> [!notation]
> - $h_l$ — the hidden state entering layer $l$; $h_1$ is the token embedding.
> - $g_l$ — the transformation applied by layer $l$.
> - $v_i$ — the value of source $i$, which is also its key: the token embedding for $i = 0$ and the output of layer $i$ for $i \ge 1$.
> - $\alpha_{i\to l}$ — the attention weight that layer $l$ gives to source $i$.
> - $q_l$ — the learned pseudo-query of layer $l$.
> - $N$ — the number of blocks in Block Attention Residuals.
> - $\operatorname{RMSNorm}$ — root-mean-square normalization, applied to a vector: each entry is divided by the root of the mean of its squares.

## Remarks

- The paper's **Block Attention Residuals** partitions the $L$ layers into $N$ blocks, sums the outputs within a block into one representation, and applies the same attention over the block representations and the token embedding. With $N = L$ it is the full form above, and with $N = 1$ it is the standard residual connection (Section 3.2).
- The source writes the transformation of layer $l$ as `$f_l$`, the width as `$d$` and the pseudo-query as `$\bm{w}_l$`; here they are $g_l$, $m$ and $q_l$.

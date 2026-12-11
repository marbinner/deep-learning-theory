---
type: definition
kind: object
family: token-mixer
variant-of: "[[DeltaNet]]"
aliases: [Gated Delta Networks]
axis: architecture
summary: A linear attention layer whose matrix-valued state is decayed by a data-dependent scalar at every position and then updated by the delta rule.
source: "[[yang2025gated]]"
locator: "Section 3.1, Eq. (10)"
mechanism: linear-attention
cost-in-length: linear
state: fixed
review: draft
---

A **Gated DeltaNet** is a [[Linear attention model (definition)|linear attention]] layer that keeps a matrix-valued state $Z_t$ and updates it at each position $t$ by the *gated delta rule*. The previous state is first scaled by a data-dependent decay $\alpha_t$, and the delta rule then erases the value that the scaled state associates with the key $c_t$ and writes the new value $v_t$ into that association with strength $\beta_t$:

$$Z_t = Z_{t-1}\left(\alpha_t\,(I - \beta_t\, c_t c_t^\top)\right) + \beta_t\, v_t c_t^\top, \qquad u_t = Z_t q_t .$$

The state is a matrix in $\mathbb{R}^{d_{\text{value}} \times d_{\text{key}}}$ whose size is fixed by the dimensions of one head, so it does not grow with the length of the sequence, and the output at position $t$ is the state applied to the query. The decay $\alpha_t \in (0,1)$ is a scalar computed from the input, and $\beta_t$ is the writing strength that the delta rule already has; the decay is what the layer adds to the plain delta rule of [[DeltaNet]], which is what remains as $\alpha_t \to 1$.

```quote
The proposed gated delta rule is simple yet effective: $\displaystyle{\mathbf{S}}_{t}={\mathbf{S}}_{t-1}\left({\color[rgb]{0,0,1}{\alpha_{t}}}({\mathbf{I}}-\beta_{t}{\bm{k}}_{t}{\bm{k}}_{t}^{\intercal})\right)+\beta_{t}{\bm{v}}_{t}{\bm{k}}_{t}^{\intercal}$ (10) where the data-dependent gating term $\color[rgb]{0,0,1}{\alpha_{t}\in(0,1)}$ controls state decay. This formulation unifies the advantages of both gating mechanisms and the delta rule: the gating term enables adaptive memory management, while the delta update structure facilitates effective key-value association learning.
```

> [!notation]
> - $Z_t$ — the state matrix of the layer at position $t$, in $\mathbb{R}^{d_{\text{value}} \times d_{\text{key}}}$; the source writes `S_t`.
> - $u_t$ — the output of the layer at position $t$; the source writes `o_t`.
> - $\alpha_t$ — the data-dependent scalar decay of the state at position $t$, in $(0,1)$; the source writes `\alpha_t`.
> - $\beta_t$ — the writing strength of the delta rule at position $t$, the learning rate of the update; the source writes `\beta_t`.
> - $d_{\text{key}}$ — the dimension of a query and of a key. The source writes `d_k`.
> - $d_{\text{value}}$ — the dimension of a value. The source writes `d_v`.

## Remarks

- The decay and the delta rule do different things, and the paper keeps them apart: setting $\alpha_t \to 0$ clears the state, and setting $\alpha_t \to 1$ leaves the pure delta rule, which updates one key-value association without touching the others. In the paper's reading the delta rule is one step of stochastic gradient descent on the regression objective $\tfrac{1}{2}\lVert Z_t c_t - v_t \rVert^2$, taken at test time with learning rate $\beta_t$, and the gate is an adaptive weight decay term in that update.
- The paper places the rule in a block that follows Llama's macro architecture: the queries, keys and values are linear projections followed by a short convolution and the [[SiLU]] activation, the queries and keys are L2-normalized, $\alpha_t$ and $\beta_t$ are linear projections of the input, and the output passes through a normalization and a gate before its output projection. The gated delta rule alone is the state update above; the rest of the block is not part of it.
- The cost in the length of the sequence is linear, and the chunkwise form of the rule (Section 3.3) is what makes it hardware-efficient: it computes each chunk of the sequence from the state at its start and the queries, keys and values inside the chunk, with matrix multiplications. The paper reports that the gate adds only marginal overhead over the delta rule, and that both are slightly slower than Mamba2 (Section 4).
- The paper trains Gated DeltaNet, two hybrids that interleave its layers with [[Sliding-window attention]] (one of them with [[Mamba-2]] layers as well), and the baselines under one setup, and reports that it surpasses Mamba2 and DeltaNet on the benchmarks it measures (Section 4). Those comparisons are of models it trained itself; they are not statements about what the rule can store.
- The key, query and value of a token are written $c_t$, $q_t$ and $v_t$, the symbols of [[Linear attention model (definition)]]; the source writes `k_t`, `q_t` and `v_t`.

---
type: assumption
axis: data
summary: "All initial token directions lie in a narrow cone around a common center, pairwise inner products at least one minus a small delta."
source: "[[karagodin2025normalization]]"
locator: "Theorem 4.3"
review: draft
---

The initial token directions of the [[Normalized attention dynamics|normalized attention dynamics]] all lie in a local cone: for all tokens $j$ and $k$,

$$\langle z_j(0), z_k(0) \rangle \ge 1 - \delta, \qquad \delta < \frac{1}{100 N^{2} \beta^{2}},$$

where $N$ is the number of tokens and $\beta$ is the inverse temperature. Under this condition the tokens are already directionally close, so the dynamics can be analyzed within one forming cluster.

> [!notation]
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.
> - $\beta$ — the inverse temperature of the self-attention: the scale of the inner products in the softmax weights.
> - $z_j(t)$ — the unit direction of token $j$ at time $t$; the source writes `\theta_j`.
> - $\delta$ — the angular width parameter of the cone, bounded by $1/(100N^2\beta^2)$.

```quote
Consider the normalized attention dynamics with $V=I_{d}$ and arbitrary $Q,K$ s.t. $\|Q^{\top}K\|\leq 1$, initialized at $\theta_{1}(0),\ldots,\theta_{n}(0)$ in a local cone, namely $\langle\theta_{j}(0),\theta_{k}(0)\rangle\geq 1-\delta$ for $\delta<1/(100n^{2}\beta^{2})$. Let the cluster center be defined as $\bar{\theta}=\frac{1}{n}\sum_{j=1}^{n}\theta_{j}$. Then the following properties hold
```

## Remarks

- The condition is on the data: it restricts the initial positions of the tokens, not the parameters of the flow.
- The source analyzes this configuration to capture the behavior of a single well-formed cluster, isolated from interference by other clusters ([[karagodin2025normalization]]). The source's direction `\theta_j` is written $z_j$ here because $\theta$ is reserved for trainable parameters.

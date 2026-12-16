---
type: assumption
axis: data
summary: "The initial token directions are pairwise orthogonal and all initial token radii are equal."
source: "[[karagodin2025normalization]]"
locator: "Theorem 4.1"
review: draft
---

For the [[Normalized attention dynamics|normalized attention dynamics]], the initial directions $z_1(0), \dots, z_N(0) \in \mathbb{S}^{d-1}$ are pairwise orthogonal,

$$\langle z_j(0), z_k(0) \rangle = \begin{cases} 1, & j = k, \\ 0, & j \neq k, \end{cases}$$

and every token has the same initial radius $r_j(0) = r_0$ for some $r_0 > 0$. This is the source's symmetric orthogonal initialization, which reduces the dynamics to two scalar quantities, the common pairwise cosine similarity and the common radius.

> [!notation]
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.
> - $z_j(t)$ — the unit direction of token $j$ at time $t$; the source writes `\theta_j`.
> - $r_j(t)$ — the radial magnitude of token $j$ at time $t$.
> - $r_0$ — the common initial radius of the tokens.

```quote
Consider the normalized attention dynamics (NA) with $Q=K=V=I_{d}$ initialized at a symmetric orthogonal configuration, i.e. $\langle\theta_{j}(0),\theta_{k}(0)\rangle=\delta_{jk}$ and $r_{j}(0)=r_{0}$ for all $j$. Then, for all $t>0$, the cosine similarity $\gamma(t)=\langle\theta_{j}(t),\theta_{k}(t)\rangle$ remains constant across all pairs $j\neq k$ and $\dot{\gamma}(t)$ for $t\to 0$ and $t\to\infty$ is given by
```

## Remarks

- The condition is on the initial token configuration. The source describes it as approximately matching randomly initialized tokens in high dimension ([[karagodin2025normalization]]).
- It requires at least $N$ dimensions for $N$ pairwise orthogonal directions to exist, and in the source's notation the token direction is written `\theta_j`, which this wiki writes $z_j$ because $\theta$ is reserved for trainable parameters.

---
type: assumption
aliases: [Sparse Boolean target with a merged staircase]
summary: The target is a function of P of d Boolean coordinates whose Fourier monomials can be ordered so that each adds at most one new variable.
axis: target
source: "[[abbe2022merged]]"
locator: "Definitions 1, 2 and 4"
review: draft
---

The target is a function $h_\star : \{-1, +1\}^P \to \mathbb{R}$ of $P$ of the $d$ Boolean input coordinates, lifted to $f_\star(x) = h_\star(x_{\mathcal{I}})$ for the set $\mathcal{I} \subseteq [d]$ of $P$ relevant coordinates. Its non-zero Fourier coefficients, viewed as subsets of $[P]$, form a **merged staircase**: they can be ordered as sets $S_1, \dots, S_r$ such that each $S_i$ adds at most one variable to the union of the earlier ones, $\lvert S_i \setminus \bigcup_{j < i} S_j \rvert \le 1$.

```quote
We say that ${\mathcal{S}}=\{S_{1},\ldots,S_{m}\}\subseteq 2^{[P]}$ is a Merged-Staircase Property (MSP) set structure if the sets can be ordered so that for each $i\in[m]$, $|S_{i}\setminus\cup_{i^{\prime}<i}S_{i^{\prime}}|\leq 1$. [...] Let ${\mathcal{S}}\subset 2^{[P]}$ be the non-zero Fourier coefficients of $h_{*}$ [...] We say that $h_{*}$ satisfies the merged-staircase property (MSP) if ${\mathcal{S}}$ is a MSP set structure.
```

> [!notation]
> - $P$ — the number of relevant Boolean coordinates of the target. Here $P$ counts coordinates, not parameters.
> - $\mathcal{I}$ — the set of the $P$ relevant coordinates of the target.
> - $h_\star$ — the latent function of the target, on the $P$ relevant coordinates.
> - $r$ — the number of relevant directions of the target.
> - $z$ — a Boolean coordinate of the target; $z_1, \dots, z_P$ are the $P$ relevant Boolean coordinates, each $\pm 1$.
> - $S_1$ — the first support of a Fourier monomial; $S_1, \dots, S_r$ are the ordered supports of the Fourier monomials of the target.

## Remarks

- A vanilla staircase $z_1 + z_1 z_2 + \dots + z_1 \cdots z_P$ is a merged staircase: each monomial adds exactly one new variable. A parity $z_1 z_2 \cdots z_P$ is not, since its single monomial involves $P$ variables at once.
- [[abbe2022merged]] prove that this property is necessary for a two-layer network trained by batch SGD in the mean-field regime to learn the target from $O(d)$ samples, and that the target is learnable almost surely over a random choice of its non-zero Fourier coefficients when the property holds; symmetric merged-staircase targets with degenerate dynamics — a measure-zero set — are excluded, and the paper's examples show they are genuinely not learnable.
- It is the target of [[Batch SGD in the mean-field regime learns exactly the merged-staircase targets]].
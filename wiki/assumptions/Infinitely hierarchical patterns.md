---
type: assumption
summary: The stored patterns are organized into a regular hierarchy of nested blocks, with a block size and an intra-block overlap at each level that become smooth functions of a continuous level variable in the limit of infinitely many levels.
axis: data
models: ["[[Hopfield network]]"]
source: "[[schimmenti2026bifurcation]]"
locator: "Supplementary Section V.A, Eqs. (S52) to (S55) and Supplementary Section V.B"
review: draft
---

The stored patterns have an **infinitely hierarchical Gram structure**. A finite hierarchy consists of $P$ patterns organized into nested partitions at levels $0, 1, \dots, D$, where level $h$ has blocks of size $s_h$ patterns with $P = s_0 > s_1 > \cdots > s_D$ and each ratio $s_h/s_{h+1}$ is an integer. Each level has an intra-block overlap $q_h$ with $0 \le q_0 \le q_1 \le \cdots \le q_D$, so that patterns sharing a finer block have a larger overlap; the corresponding Gram matrix has entries

$$G_{\mu\nu} = q_0 + \sum_{h=1}^{D} (q_h - q_{h-1})\,\mathbf{1}\{\mathrm{blk}_h(\mu) = \mathrm{blk}_h(\nu)\},$$

where $\mathrm{blk}_h(\mu)$ is the block containing pattern $\mu$ at level $h$. If in addition $s_D = 1$ and $q_D = 1$, the diagonal entries of $G$ are unity. In the continuum limit $D \to \infty$ the level index becomes a continuous variable $u \in [0, 1]$, and the block size $s(u)$ and overlap $q(u)$ are smooth functions of it.

> [!notation]
> - $P$ — the number of stored patterns.
> - $D$ — the number of hierarchical levels in the finite hierarchy.
> - $h$ — an index over the hierarchical levels, from $0$ to $D$.
> - $s$ — the block size: $s_h$ is the number of patterns in a block at level $h$, with $s_0 = P$ and integer ratio $s_h/s_{h+1}$; in the continuum limit it is $s(u)$.
> - $q$ — the intra-block overlap: $q_h$ is the overlap of patterns inside one block at level $h$, with $0 \le q_0 \le \cdots \le q_D$; in the continuum limit it is $q(u)$.
> - $G$ — the Gram matrix of the stored patterns; $G_{\mu\nu}$ is the inner product of patterns $\mu$ and $\nu$.
> - $\mu$, $\nu$ — indices over the stored patterns.
> - $\mathrm{blk}_h(\mu)$ — the block that contains pattern $\mu$ at level $h$.
> - $u$ — the continuous level variable in $[0, 1]$ after the limit.

```quote
Consider $K$ patterns organized into a sequence of nested partitions

$$\mathcal{P}_{0}\supset\mathcal{P}_{1}\supset\cdots\supset\mathcal{P}_{L},$$

(S52)

where each block at level $l$ contains $N_{l}$ patterns. We assume a regular hierarchy,

$$N_{0}=K,\qquad N_{0}>N_{1}>\cdots>N_{L},$$

(S53)

and that $N_{l}/N_{l+1}$ is an integer. The label $b_{l}(\mu)$ denotes the block containing
pattern $\mu$ at hierarchical level $l$.

We associate with every level an overlap $q_{l}$, with

$$q_{0}\leq q_{1}\leq\cdots\leq q_{L},$$

(S54)

so that patterns sharing a finer block have a larger overlap. A convenient representation of
the corresponding hierarchical Gram matrix is

$$G_{\mu\nu}=q_{0}+\sum_{r=1}^{L}\Delta q_{r}\,\delta_{b_{r}(\mu),b_{r}(\nu)},\qquad\Delta q_{r}\equiv q_{r}-q_{r-1}.$$

(S55)

If $N_{L}=1$ and $q_{L}=1$, this construction also fixes the diagonal entries to unity.
```

## Remarks

- The source writes the number of patterns as `K`, the number of levels as `L`, the block size at level `l` as `N_l`, the level index as `l`, the block map as `b_l`, and the continuous limit variable as `s`; here the number of patterns is $P$, the number of levels is $D$, the level index is $h$, the block map is $\mathrm{blk}_h$, and the continuous level variable is $u$.
- When $s_D = 1$ and $q_D = 1$, the diagonal entries of $G$ are fixed to one.

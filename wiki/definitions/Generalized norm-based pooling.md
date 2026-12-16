---
type: definition
kind: object
aliases: [GNP]
summary: A learnable norm-like pooling function that generalizes sum, mean, max and min pooling.
axis: architecture
source: "[[ko2021learning]]"
locator: "Section 3.1, Eq. (3.1), and Section 3.2"
review: draft
---

**Generalized norm-based pooling** (GNP) pools a multiset $V=\{v_i\}_{i=1}^r$ of node feature vectors $v_i\in\mathbb{R}^d$ by the element-wise rule

$$\operatorname{GNP}_j(V)=\frac{1}{r^{c}}\left(\sum_{i=1}^{r}|v_{i,j}|^{a}\right)^{1/a},$$

where $a\ne 0$ and $c$ are learnable parameters and $v_{i,j}$ is coordinate $j$ of $v_i$. With non-negative entries it includes sum, mean, max and min pooling as special cases or limits ([[ko2021learning]], Section 3.1).

> [!notation]
> - $V$ — the multiset of node feature vectors passed to the pooling function.
> - $v_i$ — the $i$-th node feature vector in $V$; $v_{i,j}$ is its coordinate $j$.
> - $r$ — the number of feature vectors in $V$.
> - $a$ — the norm exponent; the source writes `p`.
> - $c$ — the exponent of the normalization by $r$; the source writes `q`.
> - $\operatorname{GNP}$ — generalized norm-based pooling.

```quote
Let $\mathbf{V}=\{\mathbf{v}_{i}\}_{i=1}^{n}$ be a set of node features with $\mathbf{v}_{i}\in\mathbb{R}^{d}$ for $i=1,\dots,n$. We define GNP to be an element-wise function where the output for each $j$th element is

$$\textsc{GNP}_{j}(\mathbf{V})=\frac{1}{n^{q}}\left(\sum_{i=1}^{n}|v_{i,j}|^{p}\right)^{1/p},$$

where $p\in\mathbb{R}\setminus\{0\}$ and $q\in\mathbb{R}$ are learnable parameters.
GNP includes the basic pooling functions (sum, mean, max, and min) as special cases.
```

## Remarks

- The source uses `n` for the number of pooled node features rather than the training sample size; this note writes $r$ for it. It also writes the exponents as `p` and `q`; this note writes $a$ and $c$, because $p$ is the wiki's number of parameters.
- For training stability the source splits the exponent into a positive part and a negative part, mixes their outputs with a learned linear layer, and uses larger learning rates for the exponents (Section 3.2 and Section 3.3). The definition above is the single-exponent form of Section 3.1.

---
type: definition
kind: object
summary: A balanced distribution on the real line whose positive examples lie in a Cantor set and whose negative examples lie outside it.
axis: [data, target]
source: "[[malach2019deeper]]"
locator: "Section 3 and Section 5"
review: draft
---

A **Cantor distribution** is a balanced distribution $\mathcal{D}_n$ on $\mathbb{R}\times\{\pm 1\}$ in which the positive examples are drawn uniformly from $C_n^\gamma$, the points of $C_n$ at distance at least $\gamma$ from its boundary, for a fixed margin $\gamma<3^{-n}/2$, and the negative examples from $C_0\setminus C_n$, with the negative part placing weight $q_j$ on the $j$-th level $E_j=C_{j-1}\setminus C_j$. The **fine** Cantor distribution puts all of the mass of its negative examples on the deepest level, $q_1=\dots=q_{n-1}=0$ and $q_n=1$, so the negative examples lie in the smallest gaps of the last stage, while the positive examples stay uniform on $C_n^\gamma$; the distribution has no coarse-scale structure.

```quote
Indeed, we define the “fine” cantor distribution to be a distribution
concentrated on the highest level of the cantor set. Given our
previous definition, this means $p_{1},\dots,p_{n-1}=0$ and $p_{n}=1$.
The approximation curve for this distribution is therefore $P(0)=\dots=P(n-1)=\frac{1}{2}$, $P(n)=1$.
```

> [!notation]
> - $C_n$ — the $n$-th stage of the Cantor set: the union of the intervals that remain after $n$ rounds of removing the middle third.
> - $\gamma$ — the margin: a positive number below $3^{-n}/2$ such that the positive examples are drawn from the points of $C_n$ at distance at least $\gamma$ from its boundary.
> - $E_i$ — the $i$-th level of the complement of the Cantor set: $E_i=C_{i-1}\setminus C_i$.
> - $q_i$ — the probability that a negative example lies in the $i$-th level $E_i$ of the complement of the Cantor set.

## Remarks

- The source writes the level weights as $p_i$; this note writes them $q_i$ to keep $p$ for the parity functions of the page.
- The source writes the distribution as $\mathcal{D}_n$ and its domain as $\mathbb{R}^d$; the corollary used here takes $d=1$.
- The labels are fixed by membership in $C_n$, so the distribution is realizable by a network that computes the indicator of $C_n$; the data and the target are therefore one object in this setting.

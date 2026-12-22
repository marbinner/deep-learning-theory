---
type: definition
kind: quantity
summary: The inner products of the attention vectors with the hidden directions of the data, and the square root of the Gram matrix of what is left, which together fix the population loss.
source: "[[sagitova2026specialization]]"
locator: "Proposition III.1, Eq. (8)"
uses: ["[[Token extraction with hidden sequence-dependent directions]]", "[[Attention heads averaged with equal weight]]"]
review: draft
---

For [[Attention heads averaged with equal weight|averaged attention heads]] with vectors $w_1,\dots,w_J$ on data with hidden directions $u_1,\dots,u_F$, the **overlaps** are the matrices

$$q_{hf}=w_h^\top u_f,\qquad r=\left(G-q\,P^{-1}q^\top\right)^{1/2},\qquad G_{hh'}=w_h^\top w_{h'},\quad P_{ff'}=u_f^\top u_{f'} .$$

$q_{hf}$ says how far head $h$ points along direction $f$. The matrix $r$ is the size of the parts of the heads that are orthogonal to all hidden directions, and it is zero when every head lies in their span.

```quote
Here $m_{hf}$ quantifies the alignment between the head $h$ and the hidden direction $f$, while $q$ is the overlap between the heads. $r$ is the amplitude of the components that are orthogonal to the spikes
```

> [!notation]
> - $h$ — the index of a head, from $1$ to $J$.
> - $J$ — the number of heads.
> - $u_f$ — the $f$-th hidden direction of the data.
> - $F$ — the number of hidden directions.
> - $q$ — the matrix of overlaps between heads and hidden directions, in $\mathbb R^{J\times F}$; its row $q_h$ belongs to head $h$.
> - $r$ — the symmetric positive semi-definite matrix, in $\mathbb R^{J\times J}$, of the parts of the heads orthogonal to the hidden directions.
> - $G$ — the Gram matrix of the attention vectors.
> - $P$ — the Gram matrix of the hidden directions, close to the identity when $d$ is large.

## Remarks

- The pair $(q,r)$ has $JF+J(J+1)/2$ entries, however large the token dimension is.
- The source writes $q$ as `m`, $G$ as `q` and $P$ as `p`.
- These are the counterparts, for attention, of the [[Order parameters of a teacher-student model|order parameters]] of a two-layer network.

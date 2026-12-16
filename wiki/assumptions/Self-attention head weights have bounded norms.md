---
type: assumption
summary: The value matrix and combined query-key matrix of a transformer self-attention head have bounded (2,1) and spectral norms.
axis: architecture
source: "[[edelman2022inductive]]"
locator: "Section 4.2"
uses: ["[[Transformer self-attention head]]"]
review: draft
---

There are constants $\beta,\gamma,\zeta>0$ such that the value matrix $P$ and the combined query-key matrix $M$ of a [[Transformer self-attention head]] satisfy

$$\lVert P\rVert_{2,1}\le\beta,\qquad \lVert P\rVert_2\le\gamma,\qquad \lVert M^\top\rVert_{2,1}\le\zeta.$$

```quote
Let us now define the function class of self-attention heads with bounded weight norms:

$\displaystyle\mathcal{F}_{\mathsf{tf{\text{-}head}}}:=\{X\mapsto f_{\mathsf{tf{\text{-}head}}}(X;W_{V},W_{QK}):\quad\|W_{V}\|_{2,1}\leq B_{V}^{2,1},\|W_{V}\|\leq B_{V},\|W_{QK}^{\top}\|_{2,1}\leq B_{QK}^{2,1}\}.$
```

> [!notation]
> - $\beta$ — the bound on the $(2,1)$ norm of the value matrix $P$; the source writes `B_V^{2,1}`.
> - $\gamma$ — the bound on the spectral norm of the value matrix $P$; the source writes `B_V`.
> - $\zeta$ — the bound on the $(2,1)$ norm of the transpose of the query-key matrix $M$; the source writes `B_QK^{2,1}`.

## Remarks

- The source writes the value matrix as `W_V` and the combined query-key matrix as `W_QK`; this note writes them $P$ and $M$ as the definition [[Transformer self-attention head]] does. Its $(2,1)$ matrix norm takes the $2$-norm over columns and the $1$-norm over rows.
- The bounds do not depend on the context length $T$, the sequence length, or the sample size $n$: the matrices act on vectors in $\mathbb{R}^d$ and have a number of entries that does not grow with $T$.
- The bound on $\lVert P\rVert_2$ enters the covering-number bound [[A bounded-norm self-attention head has a covering number logarithmic in context length]], and the two $(2,1)$ bounds enter the same bound through their powers of $2/3$.

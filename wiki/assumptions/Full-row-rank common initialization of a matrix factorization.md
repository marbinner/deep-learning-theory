---
type: assumption
summary: Both algorithms start from factors whose stacked matrix has full row rank, with the product fixed at the given initial matrix.
axis: initialization
source: "[[stephanovitch2026label]]"
locator: "Section 2.1, Eq. (2)"
uses: ["[[Matrix sensing (definition)]]"]
review: draft
---

In matrix sensing through a two-layer linear network $M = UV^\top$ with $U \in \mathbb{R}^{d_1 \times m}$ and $V \in \mathbb{R}^{d_2 \times m}$, the two factors start at $U_0, V_0$ whose stacked matrix

$$W_0 := \begin{pmatrix} U_0 \\ V_0 \end{pmatrix}$$

has full row rank, so that $U_0$ and $V_0$ are each full row rank, and the initial product is a given matrix $M_0 = U_0 V_0^\top$. Both algorithms being compared start from this same initialization.

```quote
Fix any matrix $M_{0}\in\mathbb{R}^{d_{1}\times d_{2}}$ and factors $U_{0}\in\mathbb{R}^{d_{1}\times m},\qquad V_{0}\in\mathbb{R}^{d_{2}\times m},$ such that $U_{0}V_{0}^{\mathsf{T}}=M_{0},\qquad W_{0}:=\begin{pmatrix}U_{0}\\ V_{0}\end{pmatrix}\text{ has full row rank}.$ [...] Both algorithms start from the same initialization $(U_{0},V_{0})$. In particular, $U_{0}$ and $V_{0}$ are each full row rank.
```

> [!notation]
> - $W_0$ — the stacked matrix of the two initial factors.
> - $M$ — the matrix being recovered, of size $d_1 \times d_2$; the factors $U$ and $V$ of the product $M = UV^\top$ are those of [[Matrix sensing (definition)]].
> - $\alpha$ — the scale of the initialization, measured by the smallest singular values of the factors.

## Remarks

- The condition is on the shape of the initialization, not on its scale: the scale is a separate condition, and the source's large-initialization requirement enters through the smallest singular values $\alpha_{\rm init} = \min\{\sigma_{\min}(U_0), \sigma_{\min}(V_0)\}$ of the two factors.
- The condition is on the shape of the initialization and fixes no scale: the source's Lemma 11 shows that every fixed $M_0$ admits full-stack-rank factorizations at arbitrarily large $\alpha_{\rm init}$.
- The source uses full row rank to keep the sharpness flow bounded away from degenerate factorizations: the expanding direction at a constrained critical point shows up in the factors only when their stack has full row rank (Appendix C of [[stephanovitch2026label]]).
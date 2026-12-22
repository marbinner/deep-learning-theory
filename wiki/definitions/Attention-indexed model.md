---
type: definition
kind: object
axis: [data, target]
summary: A learning problem whose loss sees a sequence of Gaussian tokens only through the scores z_s' A_k z_s'' of a fixed number of d by d attention matrices, whose rank may grow with the dimension.
source: "[[xu2026highdimensional]]"
locator: "Section 2 and Assumption 1"
models: ["[[Teacher-student setup]]"]
review: draft
---

The input is a sequence of $T$ tokens $z_1,\dots,z_T\in\mathbb R^d$. They are jointly Gaussian with mean zero, and tokens $s$ and $s'$ have covariance $C_{ss'}I_d$. The model and the target are described by $M$ matrices $A_1,\dots,A_M\in\mathbb R^{d\times d}$, some of them trained and the others fixed, such as those of a teacher. An **attention-indexed model** is a problem whose loss depends on the tokens only through the scores

$$g_{ss'k}=\frac{1}{\sqrt d}\,z_s^\top A_k\,z_{s'}\qquad(s,s'\leq T,\ k\leq M).$$

The matrices have **extensive rank**: as $d\to\infty$, the operator norm of each is of smaller order than its Frobenius norm. So no fixed number of directions carries an attention matrix.

```quote
Let the data vectors $x_{1},\dots,x_{L}\in\mathbb{R}^{d}$ be jointly Gaussian with zero mean and covariance given by $\mathbb{E}[x_{ia}x_{jb}]=\mathcal{C}_{ij}\delta_{ab}$, where $C\in\mathbb{R}^{L\times L}$ is a PSD matrix. [...] We consider losses of the form [...] While Assumptions 1.2 and 1.3 are primarily regularity conditions, Assumption 1.1 identifies the extensive-rank regime of interest here.
```

> [!notation]
> - $T$ — the number of tokens of a sequence.
> - $z_s$ — the token at position $s$, a vector in $\mathbb R^d$.
> - $s$ — a position in the sequence.
> - $C$ — the covariance matrix between positions, in $\mathbb R^{T\times T}$.
> - $M$ — the number of attention matrices, trained and fixed together.
> - $A_k$ — the $k$-th attention matrix, the product of a query matrix and a key matrix.
> - $g$ — the array of the scores.

## Remarks

- In the general definition of the source a matrix may also depend on the pair of positions, `S^k_{ij}`. Its theorems on training have one matrix $A_k$ for all pairs, and this note does the same.
- The simplest case is one trained matrix and one fixed teacher matrix, $M=2$. With one token, $T=1$, the scores are quadratic forms and the model is a network with quadratic hidden units.
- The source shows that an attention-only transformer of several layers and heads can be written in this form: the matrices are then products of query-key matrices and value matrices of different layers (Appendix B.1). Its theorems on training are for matrices $A_k$ that are trained themselves, or through two factors, not for every matrix of such a network.
- In the limit $d\to\infty$ the scores are jointly Gaussian, so the population loss depends only on the traces $\frac{1}{\sqrt d}\operatorname{tr}A_k$, $\frac1d\operatorname{tr}A_kA_l$ and $\frac1d\operatorname{tr}A_kA_l^\top$ (Theorem 1).
- The source writes $T$ as `L`, $M$ as `K` and $A_k$ as `S^k`.

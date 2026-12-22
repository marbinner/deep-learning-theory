---
type: definition
kind: quantity
aliases: [Canonical correlations of two views, Canonical directions of two views, Nonlinear canonical correlation analysis]
summary: The correlations between functions of one view and functions of the other, taken along pairs of functions that are matched one to one and are maximally correlated in turn.
source: "[[arbel2026peira]]"
locator: "Definition 4.1"
review: draft
---

Let $x_1$ and $x_2$ be two views of one example, drawn together. Suppose that there are functions $u_1, u_2, \dots$ of the first view, functions $v_1, v_2, \dots$ of the second, and numbers $1 \ge c_1 \ge c_2 \ge \dots > 0$ such that each family is orthonormal, $\mathbb{E}[u_i(x_1)u_j(x_1)] = \mathbb{E}[v_i(x_2)v_j(x_2)] = \mathbf{1}\{i=j\}$, and each function has one partner,

$$\mathbb{E}\bigl[u_i(x_1)\, v_j(x_2)\bigr] = c_i \, \mathbf{1}\{i=j\} .$$

Suppose also that nothing correlated is left over: a square-integrable function $\chi$ of one view that is orthogonal to the family of that view has $\mathbb{E}[\chi\,\omega] = 0$ for every square-integrable function $\omega$ of the other view. Then the $c_i$ are the **canonical correlations** of the two views, and the $u_i$ and $v_i$ are their **canonical directions**. Their number may be infinite.

```quote
The distribution $\mathbb{P}$ is said to admit a nonlinear canonical correlation decomposition, in the sense of Michaeli et al. [2015], if there exist orthonormal families $(\psi_{i})_{1\leq i\leq{{\color[rgb]{0,0,0}R}}}$ and $(\xi_{i})_{1\leq i\leq{{\color[rgb]{0,0,0}R}}}$ of $L^{2}(\mathbb{P}_{X})$ and $L^{2}(\mathbb{P}_{Y})$, and a non-increasing sequence $(c_{i})_{1\leq i\leq{{\color[rgb]{0,0,0}R}}}\subset(0,1]$, where ${{\color[rgb]{0,0,0}R}}$ may be infinite, such that $\mathbb{E}[\psi_{i}(x)\xi_{i}(y)]=c_{i}$ and $\mathbb{E}[\psi_{i}(x)\xi_{j}(y)]=0\quad\text{for }i\neq j$. Moreover, the families exhaust all cross-correlated directions: [...] The functions $\psi_{i}$ and $\xi_{i}$ are called the nonlinear canonical directions, and the scalars $c_{i}$ are the canonical correlations, which quantify the strength of the shared signal along the $i$-th direction.
```

> [!notation]
> - $x_1$, $x_2$ — the two views of one example, drawn together.
> - $u_i$ — the $i$-th canonical direction of the first view, a function of $x_1$.
> - $v_i$ — the $i$-th canonical direction of the second view, a function of $x_2$.
> - $c_i$ — the $i$-th canonical correlation: the correlation of $u_i(x_1)$ with $v_i(x_2)$.
> - $\chi$, $\omega$ — any square-integrable functions of the one view and of the other.

## Remarks

- The means are not subtracted. So the constant function $1$ of either view is a canonical direction, with correlation $1$. The source uses $c_1 = 1$ in its proofs (Appendices B.5 and C.1.2). When the correlations are distinct, the first canonical direction is the constant, every later direction has mean zero, and every later correlation is below one. This matters for reading the results: a representation that holds the first direction alone gives every input the same vector.
- The functions are arbitrary, not linear. Classical canonical correlation analysis restricts them to linear functions of the two views.
- The source writes the views `x` and `y`, the directions `ψ_i` and `ξ_i`, and their number `R`. The wiki uses these letters for an input, a label and the risk.

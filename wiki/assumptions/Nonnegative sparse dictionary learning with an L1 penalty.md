---
type: assumption
axis: objective
summary: A dictionary of unit-norm atoms reconstructs each datapoint with nonnegative sparse code, minimizing squared error plus twice the L1 penalty strength times the code norm.
source: "[[dorrell2026optimality]]"
locator: "Section 3, equation (1)"
review: draft
---

The dictionary learning objective minimizes over a dictionary of unit-norm atoms $v_j \in \mathbb{R}^d$, a bias $\mu \in \mathbb{R}^d$, and nonnegative codes $z^{(i)} \in \mathbb{R}^m$ for datapoints $x_i$ the average over $i$ of

$$\lVert \Psi z^{(i)} + \mu - x_i \rVert_2^2 + 2\lambda \lVert z^{(i)} \rVert_1,$$

where $\Psi$ has columns $v_j$ and $\lambda > 0$ is the penalty strength. The constraint $z^{(i)} \ge 0$ is entrywise, and the atoms have unit Euclidean norm.

```quote
The objective has two terms, the reconstruction error that ensures accurate fitting of the data, and an L1 penalty that encourages sparseness (we define $\lambda$ with a $2$ for later convenience). Without constraints, a trivial approach to decreasing the loss involves simultaneously scaling up ${\bm{W}}$ and down ${\bm{z}}^{[i]}$. Following Bricken et al. (2023), we control this by constraining each dictionary column, ${\bm{w}}_{d}$, to be unit norm. Finally, ${\bm{z}}^{[i]}\geq 0$ is a common but non-essential choice that reflects the idea that components should contribute in one direction.
```

> [!notation]
> - $v_j$ — the $j$-th unit-norm atom of the dictionary, a vector in $\mathbb{R}^d$.
> - $\Psi$ — the dictionary matrix whose columns are the atoms $v_j$.
> - $z^{(i)}$ — the nonnegative code vector of datapoint $i$, a vector in $\mathbb{R}^m$.
> - $\mu$ — the bias vector of the reconstruction.

## Remarks

The source writes the dictionary as `{\bm{W}}`, its atoms as `{\bm{w}}_{d}`, its codes as `{\bm{z}}^{[i]}`, the number of atoms as `d_z` and the data dimension as `d_x`; this page writes $\Psi$, $v_j$, $z^{(i)}$, $m$ and $d$. The source defines the penalty with the factor $2$ in the objective and in the quote; this page keeps that convention.

The source studies the ideal dictionary learning problem with optimized codes rather than a particular amortized encoder, and says the results describe the constraints of dictionary learning optimality on the representations.

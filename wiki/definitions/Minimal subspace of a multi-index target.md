---
type: definition
kind: object
summary: The smallest subspace of a multi-index target's index subspace whose orthogonal complement consists only of directions with directional exponent above the minimum.
source: "[[arnaboldi2024repetita]]"
locator: "Definition 3"
models: ["[[Multi-index models]]"]
review: draft
---

Let $y = g(Ux)$ be a [[Multi-index model (definition)|multi-index target]] on Gaussian inputs, with index subspace $\mathcal{U}$ and link $g$. For a direction $v \in \mathcal{U}$, the **directional information exponent** $\kappa_v$ is the smallest integer $k \ge 1$ such that

$$\mathbb{E}\bigl[y\,\mathrm{He}_k(\langle v, x\rangle)\bigr] \ne 0 .$$

Its **directional polynomial generative exponent** $\ell_{p,v}^\star$ is the smallest $k \ge 1$ for which there exists a real polynomial $P_v$ with

$$\mathbb{E}\bigl[P_v(y)\,\mathrm{He}_k(\langle v, x\rangle)\bigr] \ne 0 .$$

The source sets $\kappa = \min_{v \in \mathcal{U}} \kappa_v$ and $\ell_p^\star = \min_{v \in \mathcal{U}} \ell_{p,v}^\star$. The **minimal subspace** $U^\star \subseteq \mathcal{U}$ is the smallest subspace $U$ such that every direction $v$ orthogonal to $U$ has $\kappa_v > \kappa$, for the information exponent, or $\ell_{p,v}^\star > \ell_p^\star$, for the polynomial generative exponent.

```quote
Let $\mathbf{v}\in V^{\star}$. The Information Exponent $\ell_{\mathbf{v}}$ (resp. Polynomial Generative Exponent $\ell^{\star}_{\mathbf{v}}$) of $y$ in the direction $\mathbf{v}$ is the smallest $k$ such that

$$\mathbb{E}\left[yH_{k}(\langle\mathbf{v},\mathbf{z}\rangle)\right]\neq 0\quad(\text{resp.}\ \mathbb{E}\left[p_{\mathbf{v}}(y)H_{k}(\langle\mathbf{v},\mathbf{z}\rangle)\right]\neq 0)$$

for a polynomial $p_{\mathbf{v}}$. We also let $\ell=\min_{\mathbf{v}}\ell_{\mathbf{v}}$ and $\ell_{p}^{\star}=\min_{\mathbf{v}}\ell^{\star}_{\mathbf{v}}$. The minimal subspace $U^{\star}\subseteq V^{\star}$ is defined as the smallest subspace $U$ such that $\ell_{\mathbf{v}}>\ell$ (resp. $\ell_{\mathbf{v}}^{\star}>\ell_{p}^{\star}$) for every $v\in U^{\bot}$.
```

> [!notation]
> - $v$ — a direction in the index subspace of the target.
> - $\kappa_v$ — the directional information exponent of the target along $v$.
> - $\ell_{p,v}^\star$ — the directional polynomial generative exponent of the target along $v$.
> - $P_v$ — a real polynomial transform of the label used along the direction $v$.
> - $\mathrm{He}_k$ — the $k$-th Hermite polynomial.
> - $U^\star$ — the minimal subspace of the index subspace whose orthogonal complement consists of directions with exponent above the minimum.

## Remarks

- The source writes the index subspace as `V^*`, the direction as a bold `v`, the input as `z`, and the transforming polynomial as `p_v`; this note writes $\mathcal{U}$, $v$, $x$ and $P_v$, in the wiki's notation.
- The subspace $U^\star$ is the part recovered when $\ell_p^\star = 1$ in the multi-index theorem of [[arnaboldi2024repetita]]; it is not in general the whole index subspace.

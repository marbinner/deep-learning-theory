---
type: definition
kind: object
summary: A primary min-max problem with a Gaussian matrix, its auxiliary problem with two Gaussian vectors, and the admissible sequences to which the convex Gaussian min-max theorem applies.
source: "[[thrampoulidis2014gaussian]]"
locator: "Definition II.1 and Eqs. (14a)–(14b)"
review: draft
---

Let $G \in \mathbb{R}^{n \times p}$, $g \in \mathbb{R}^{n}$ and $h \in \mathbb{R}^{p}$ be matrices and vectors, let $\mathcal{S}_u \subset \mathbb{R}^{p}$ and $\mathcal{S}_v \subset \mathbb{R}^{n}$ be compact sets, and let $\psi$ be a continuous function on $\mathcal{S}_u \times \mathcal{S}_v$. The **primary optimization** and **auxiliary optimization** are

$$\Phi(G) = \min_{u \in \mathcal{S}_u} \max_{v \in \mathcal{S}_v} \left\{ v^\top G u + \psi(u,v) \right\},$$

$$\Xi(g,h) = \min_{u \in \mathcal{S}_u} \max_{v \in \mathcal{S}_v} \left\{ \lVert u \rVert \, g^\top v + \lVert v \rVert \, h^\top u + \psi(u,v) \right\}.$$

A **GMT-admissible sequence** is a sequence of such matrix, vectors, compact sets and continuous functions, indexed by a growing size, with $G \in \mathbb{R}^{n \times p}$ and $n = n(p)$.

```quote
The sequence $\{\mathbf{G}^{(n)},\mathbf{g}^{(n)},\mathbf{h}^{(n)},{\mathcal{S}}_{\mathbf{x}}^{(n)},{\mathcal{S}}_{\mathbf{y}}^{(n)},\psi^{(n)}(\cdot,\cdot)\}_{n\in\mathbb{N}}$ indexed by n is said to be a GMT admissible sequence if $m=m(n)$ and if for all $n\in\mathbb{N}$: $\mathbf{G}^{(n)}\in\mathbb{R}^{m\times n},\mathbf{h}^{(n)}\in\mathbb{R}^{n},\mathbf{g}^{(n)}\in\mathbb{R}^{m}$, ${\mathcal{S}}_{\mathbf{x}}^{(n)}\subset\mathbb{R}^{n}$ and ${\mathcal{S}}_{\mathbf{y}}^{(n)}\subset\mathbb{R}^{m}$ are compact sets, $\psi^{(n)}:{\mathcal{S}}_{\mathbf{x}}^{(n)}\times{\mathcal{S}}_{\mathbf{y}}^{(n)}\rightarrow\mathbb{R}$ is a continuous function.
```

> [!notation]
> - $G$, $g$, $h$ — the matrix of the primary problem and the two vectors of the auxiliary problem: $G \in \mathbb{R}^{n \times p}$, $g \in \mathbb{R}^{n}$ and $h \in \mathbb{R}^{p}$.
> - $u$ — the minimization variable of the primary and auxiliary problems, in $\mathbb{R}^{p}$.
> - $v$ — the maximization variable of the primary and auxiliary problems, in $\mathbb{R}^{n}$.
> - $\mathcal{S}_u$ — the compact domain of $u$; the same symbol with subscript $v$ is the compact domain of $v$.
> - $\psi$ — the continuous coupling function on $\mathcal{S}_u \times \mathcal{S}_v$.
> - $\Phi$ — the optimal value of the primary optimization at $G$.
> - $\Xi$ — the optimal value of the auxiliary optimization at $g$ and $h$.

## Remarks

- The source writes the row size as `m` and the column size as `n`, and writes the optimization variables as `\mathbf{x}` and `\mathbf{y}`. This note writes the column size as $p$ and the row size as $n$, and the variables as $u$ and $v$, to reserve $x$, $y$ and $m$ for the wiki's inputs, labels and width.
- The convex Gaussian min-max theorem adds that $G$, $g$ and $h$ have independent standard normal entries ([[Standard Gaussian comparison variables]]) and, for its sharpest statements, that the domains are convex and $\psi$ is convex-concave ([[Compact convex domains with a convex-concave coupling]]).

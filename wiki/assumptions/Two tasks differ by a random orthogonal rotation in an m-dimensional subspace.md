---
type: assumption
summary: The second task's data matrix is the first task's data matrix multiplied by a random orthogonal transformation that rotates a random subspace and fixes its orthogonal complement.
axis: data
source: "[[goldfarb2024joint]]"
locator: "Section 2.1, Eq. (2.1)"
review: draft
---

The two tasks have examples in input dimension $d$ and share one label vector. The first task's data matrix $X_1$ is arbitrary. The second task's data matrix is $X_2=X_1Z$, where $Z$ is the Haar-random orthogonal transformation

$$Z=Q_d\begin{pmatrix}Q_\rho & 0\\ 0 & I_{d-\rho}\end{pmatrix}Q_d^\top,$$

with $Q_\rho$ and $Q_d$ independent Haar-random orthogonal matrices of dimensions $\rho$ and $d$. Thus $Z$ rotates a uniformly random $\rho$-dimensional subspace and leaves its orthogonal complement fixed; when $\rho=d$ it is a fully random rotation.

```quote
Formally, we consider two regression tasks given by two $p$-dimensional data matrices ${\mathbf{X}_{1},\mathbf{X}_{2}\in\mathbb{R}^{n\times p}}$
and a single label vector $\mathbf{y}\in\mathbb{R}^{n}$.
The first data matrix $\mathbf{X}_{1}$ can be arbitrary.
For ease of notation, we often denote $\mathbf{X}\triangleq\mathbf{X}_{1}$.

The second task’s data matrix $\mathbf{X}_{2}$ is given by rotating the first task’s $p$-dimensional data in a random $m$-dimensional subspace for some $m\in\left[{p}\right]$.
Specifically, we set
$\mathbf{X}_{2}=\mathbf{X}_{1}\mathbf{O}=\mathbf{X}\mathbf{O}$,
where $\mathbf{O}\in\mathbb{R}^{p\times p}$ is a random orthogonal operator defined as, [...] and $\mathbf{Q}_{m}\sim{O}\left(m\right),\mathbf{Q}_{p}\sim{O}\left(p\right)$
are orthogonal operators, sampled “uniformly”, i.e., using the Haar measure of the orthogonal group.
```

> [!notation]
> - $X_1,X_2$ — the data matrices of tasks 1 and 2; the source writes them `\mathbf{X}_{1},\mathbf{X}_{2}` and often calls $X_1$ by $X$.
> - $\rho$ — the dimension of the randomly rotated subspace; the source writes it `m`.
> - $Z$ — the random orthogonal transformation from task 1's data to task 2's; the source writes it `\mathbf{O}`.
> - $Q_\rho,Q_d$ — Haar-random orthogonal matrices of dimensions $\rho$ and $d$; the source writes them `\mathbf{Q}_m,\mathbf{Q}_p`.

## Remarks

- This is a one-step random orthogonal transformation between two tasks, not a sequence of tasks whose shared latent subspace rotates gradually over time.
- The source introduces it as a mathematically tractable version of permutation tasks, where labels stay fixed while input features are mixed, and notes that $\rho=d$ reduces to the random rotations of Goldfarb and Hand (2023).

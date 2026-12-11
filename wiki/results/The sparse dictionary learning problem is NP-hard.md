---
type: result
summary: "Least-squares dictionary learning with a hard sparsity constraint on the coefficients is NP-hard: for two atoms and one non-zero coefficient per signal, no polynomial-time algorithm reaches an ε-optimal solution unless P = NP."
rigor: proved
kind: theorem
provenance: published
source: "[[razaviyayn2015computational]]"
locator: "Theorem 1, Section III"
assumes: []
independent-of: ["architecture", "initialization", "target"]
models: []
architectures: []
review: draft
---

The sparse dictionary learning problem stated as least-squares reconstruction over a dictionary and coefficient matrix, with the constraint that every coefficient vector has at most $s$ non-zeros, is NP-hard. Writing $\mathbf{Y}$ for the matrix of training signals, $\mathbf{A}$ for the dictionary and $\mathbf{C}$ for the coefficient matrix — the source writes the coefficient matrix `$\mathbf{X}$`; this note writes `$\mathbf{C}$` because `$\mathbf{X}$` already names the signal matrix in [[Sparse dictionary learning (objective)]] — the $\ell_0$ constraint is on the $i$-th column of $\mathbf{C}$, not on the signals — the problem is

$$\min_{\mathbf{A},\mathbf{C}} \; \lVert \mathbf{Y} - \mathbf{A}\mathbf{C} \rVert_{\mathrm{F}}^2 \quad \text{s.t.} \quad \lVert \mathbf{C}_{:,i} \rVert_0 \le s \;\; \forall i,$$

and the source proves: for $s = 1$ and two atoms, there is no polynomial-time algorithm in the number of signals $N$, the signal dimension and $\lceil 1/\varepsilon \rceil$ that finds an $\varepsilon$-optimal solution unless $\mathrm{P} = \mathrm{NP}$. A point is $\varepsilon$-optimal when its reconstruction error is at most $\varepsilon$ above the optimum.

```quote
Assume $s=1$ and $k=2$. Then finding an $\varepsilon$-optimal algorithm for solving (2) is NP-hard. More precisely, there is no polynomial time algorithm in $N,n,\lceil{\frac{1}{\varepsilon}}\rceil$ that can solve (2) to $\varepsilon$-optimality, unless $P=NP$.
```

> [!notation]
> - $\mathbf{Y}$ — the matrix of the training signals, one signal per column.
> - $\mathbf{C}$ — the coefficient matrix, the coefficients as columns, $\mathbf{C} = [\mathbf{c}^{1}, \dots, \mathbf{c}^{N}]$; the source writes the coefficient matrix `$\mathbf{X}$`, and its $\ell_0$ constraint $\lVert \mathbf{C}_{:,i} \rVert_0 \le s$ is on the $i$-th column.
> - $\mathbf{A}$ — the dictionary: a matrix whose columns are the atoms.
> - $\mathbf{c}$ — a column of the coefficient matrix $\mathbf{C}$: the coefficient vector of one signal, a vector in $\mathbb{R}^{k}$ for $k$ atoms; the source writes it `$\mathbf{x}_i$` for the $i$-th.
> - $N$ — the number of training signals.
> - $s$ — the bound on the number of non-zero coefficients of every signal.
> - $\varepsilon$ — the accuracy of an approximate solution: a point whose reconstruction error is at most $\varepsilon$ above the optimum.
> - $\mathrm{P}$ — the complexity class of problems solvable in polynomial time.
> - $\mathrm{NP}$ — the complexity class of problems whose solutions are checkable in polynomial time.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Proof

In the source, Section III. The proof reduces the densest cut problem to problem (3), which adds the linear constraint that every coefficient vector sums to one to the formulation of Theorem 1, and then to problem (4), which is of the form (2). Claims 1-3 of the source relate the optimal values of the two problems and of the densest cut instance, with $\varepsilon = \frac{28}{3N^{3}}$: an instance of densest cut on a graph becomes a dictionary learning instance whose data forces every $\varepsilon$-optimal solution to encode a bipartition, so an efficient algorithm for the dictionary problem would solve densest cut.

## Remarks

- The hardness is for the formulation with the hard $\ell_0$ constraint; the source states no hardness result for the $\ell_1$-penalized form. The same paper proposes a successive convex approximation scheme whose iterates converge to the set of stationary points under certain mild assumptions, and reports image-denoising PSNR values comparable to K-SVD in simulation.
---
type: result
summary: For symmetric matrices A and E, the i-th eigenvalue of A + E differs from the i-th eigenvalue of A by at most the operator norm of E.
rigor: proved
kind: theorem
provenance: published
source: "[[eldridge2018unperturbed]]"
locator: "Theorem 1"
about: ["[[Matrix perturbation theory]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Matrix perturbation (definition)]]"]
review: draft
---

Let $A, E \in \mathbb{R}^{N \times N}$ be symmetric and let $\tilde{A} = A + E$ be the [[Matrix perturbation (definition)|perturbation]] of $A$ by $E$. Let $\mu_1 \ge \dots \ge \mu_N$ be the eigenvalues of $A$ and $\tilde{\mu}_1 \ge \dots \ge \tilde{\mu}_N$ those of $\tilde{A}$, each counted with multiplicity. Then for every $i \in \{1, \dots, N\}$,

$$|\mu_i - \tilde{\mu}_i| \le \lVert E \rVert,$$

where $\lVert E \rVert$ is the operator norm, the largest absolute eigenvalue of $E$.

> [!notation]
> - $A$ — the unperturbed symmetric matrix.
> - $E$ — the symmetric perturbation added to $A$.
> - $\tilde{A}$ — the perturbed matrix $A + E$.
> - $N$ — the number of rows and columns of the matrices.
> - $\mu$ — an eigenvalue of $A$; the index $i$ counts the eigenvalues of $A$ and of $\tilde{A}$ in decreasing order, with multiplicity.

```quote
Let the eigenvalues of $M$ be $\lambda_{1}\geq\cdots\geq\lambda_{n}$ and the eigenvalues of $M+H$ be $\tilde{\lambda}_{1}\geq\cdots\geq\tilde{\lambda}_{n}$. Denote by $\lVert H\rVert$ the spectral norm
of $H$; that is, the largest eigenvalue of $H$ in absolute value. We have:

#### Theorem 1 (Weyl’s theorem) .

For any $i\in[n]$, $\lvert\lambda_{i}-\tilde{\lambda}_{i}\rvert\leq\lVert H\rVert.$
```

## Proof

The source states the theorem in Section 1 without proof and cites Weyl for it. For symmetric matrices the theorem says that the map that lists eigenvalues in decreasing order is 1-Lipschitz in the operator norm: the eigenvalues of $A+E$ move by no more than $\lVert E \rVert$, and the bound is sharp for a perturbation along an eigenvector that shifts one eigenvalue by its norm.

## Remarks

- The source writes the two matrices as `M` and `M+H`, and the perturbation as `H`; this note writes $A$, $A+E$ and $E$.
- The source writes the norm as `\lVert H\rVert`, the spectral norm, which for symmetric matrices is the largest absolute eigenvalue of $H$ and equals the operator norm $\lVert E \rVert$ used here.

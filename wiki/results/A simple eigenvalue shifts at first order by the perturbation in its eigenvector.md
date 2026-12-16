---
type: result
summary: For a symmetric matrix A with a simple eigenvalue and a symmetric perturbation E, the eigenvalue shift is the Rayleigh quotient of E in the eigenvector plus a remainder of order the squared norm of E over the gap.
rigor: proved
kind: proposition
provenance: published
source: "[[tran2026regional]]"
locator: "Section 3.3.4"
about: ["[[Matrix perturbation theory]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Matrix perturbation (definition)]]"]
review: draft
---

Let $A, E \in \mathbb{R}^{N \times N}$ be symmetric and let $\tilde{A} = A + E$ be the [[Matrix perturbation (definition)|perturbation]] of $A$ by $E$. Let $\mu_1 \ge \dots \ge \mu_N$ be the eigenvalues of $A$, with orthonormal eigenvectors $u_1, \dots, u_N$, and suppose that $\mu_k$ is simple, with gap

$$\delta_k := \min_{i \ne k} |\mu_i - \mu_k| > 0.$$

Let $\tilde{\mu}_k$ be the $k$-th largest eigenvalue of $\tilde{A}$. Then as $\lVert E \rVert \to 0$,

$$\tilde{\mu}_k = \mu_k + u_k^\top E u_k + O\left(\frac{\lVert E \rVert^2}{\delta_k}\right).$$

> [!notation]
> - $A$ — the unperturbed symmetric matrix.
> - $E$ — the symmetric perturbation added to $A$.
> - $\tilde{A}$ — the perturbed matrix $A + E$.
> - $N$ — the number of rows and columns of the matrices.
> - $\mu$ — an eigenvalue of $A$; the index $k$ selects a simple eigenvalue in decreasing order, and $\tilde{\mu}_k$ is the corresponding eigenvalue of $\tilde{A}$.
> - $u$ — a unit eigenvector of $A$; the index $k$ pairs $u_k$ with $\mu_k$.
> - $\delta$ — the gap from the simple eigenvalue $\mu_k$ to the rest of the spectrum of $A$; the index $k$ names the eigenvalue whose gap it is.

```quote
#### 3.3.4. The derivative of an eigenvalue

Matrix analysis allows us to compute the derivative of $\lambda_{p}$ with respect to a small change.
In particular, if $\lambda_{p}$ is simple (i.e., $\delta_{(p)}>0$) and $\|E\|\rightarrow 0$,
one has $\tilde{\lambda}_{p}=\lambda_{p}+u_{p}^{\top}Eu_{p}+O\big(\frac{\|E\|^{2}}{\delta_{(p)}}\big)$; see, e.g., [44, 21].
The linear term $u_{p}^{\top}Eu_{p}$ is in the same spirit as our directional perturbation parameter $x$ (see Definition (2)). However, the above expansion is useful only when the $O\big(\frac{\|E\|^{2}}{\delta_{(p)}}\big)$ remainder is sufficiently small, a condition that is often too restrictive in applications.
```

## Proof

The source states the expansion in Section 3.3.4 and cites standard matrix analysis for it. It is the first-order term of the perturbation series of an isolated simple eigenvalue: writing the perturbed unit eigenvector as $u_k$ plus a vector orthogonal to $u_k$, projecting the eigenvalue equation onto $u_k$ and onto its orthogonal complement expresses the eigenvalue shift as the quadratic form of the perturbation in $u_k$ plus a term involving that orthogonal part, and solving on the complement gives an orthogonal part of norm $O(\lVert E \rVert/\delta_k)$ and hence the stated remainder.

## Remarks

- The source writes the matrix size as `n`, the eigenvalue index as `p`, the gap as `\delta_{(p)}`, and the norm as `\|E\|`. This note writes the size as $N$, the index as $k$, the gap as $\delta_k$, and the operator norm as $\lVert E \rVert$.
- The expansion is asymptotic as $\lVert E \rVert \to 0$. The source notes that it is useful only when the remainder $O(\lVert E \rVert^2 / \delta_k)$ is small, which it says is often too restrictive in applications.

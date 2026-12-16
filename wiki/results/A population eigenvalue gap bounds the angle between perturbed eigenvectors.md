---
type: result
summary: When a symmetric matrix A is perturbed by E, the sine of the angle between an eigenvector of A and the corresponding eigenvector of A + E is at most twice the operator norm of E over the gap around that eigenvalue of A.
rigor: proved
kind: corollary
provenance: published
source: "[[yu2015useful]]"
locator: "Corollary 3"
about: ["[[Matrix perturbation theory]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Matrix perturbation (definition)]]"]
review: draft
---

Let $A, E \in \mathbb{R}^{N \times N}$ be symmetric and let $\tilde{A} = A + E$ be the [[Matrix perturbation (definition)|perturbation]] of $A$ by $E$. Let $\mu_1 \ge \dots \ge \mu_N$ be the eigenvalues of $A$ with orthonormal eigenvectors $v_1, \dots, v_N$. Fix $k \in \{1, \dots, N\}$ and assume that

$$\min(\mu_{k-1} - \mu_k,\, \mu_k - \mu_{k+1}) > 0,$$

where $\mu_0 := \infty$ and $\mu_{N+1} := -\infty$. Let $\tilde{\mu}_1 \ge \dots \ge \tilde{\mu}_N$ be the eigenvalues of $\tilde{A}$, with unit eigenvectors $\tilde{v}_1, \dots, \tilde{v}_N$, and let $\psi$ be the angle between $v_k$ and $\tilde{v}_k$, so that $\sin\psi = \sqrt{1 - (v_k^\top \tilde{v}_k)^2}$. Then

$$\sin\psi \le \frac{2\lVert E \rVert}{\min(\mu_{k-1} - \mu_k,\, \mu_k - \mu_{k+1})}.$$

Moreover, if $\tilde{v}_k^\top v_k \ge 0$, then

$$\lVert \tilde{v}_k - v_k \rVert \le \frac{2^{3/2}\lVert E \rVert}{\min(\mu_{k-1} - \mu_k,\, \mu_k - \mu_{k+1})}.$$

> [!notation]
> - $A$ — the unperturbed symmetric matrix.
> - $E$ — the symmetric perturbation added to $A$.
> - $\tilde{A}$ — the perturbed matrix $A + E$.
> - $N$ — the number of rows and columns of the matrices.
> - $\mu$ — an eigenvalue of $A$; the index $k$ selects one eigenvalue in decreasing order, and $\tilde{\mu}$ is the corresponding eigenvalue of $\tilde{A}$.
> - $v$ — a unit eigenvector of $A$; the index $k$ pairs it with $\mu_k$, and $\tilde{v}$ is the corresponding unit eigenvector of $\tilde{A}$.
> - $\psi$ — the angle between the unit eigenvectors $v_k$ and $\tilde{v}_k$, with $\sin\psi = \sqrt{1 - (v_k^\top \tilde{v}_k)^2}$.

```quote
#### Corollary 3 .

Let $\Sigma,\hat{\Sigma}\in\mathbb{R}^{p\times p}$ be symmetric, with eigenvalues $\lambda_{1}\geq\ldots\geq\lambda_{p}$ and $\hat{\lambda}_{1}\geq\ldots\geq\hat{\lambda}_{p}$ respectively. Fix $j\in\{1,\ldots,p\}$, and assume that $\min(\lambda_{j-1}-\lambda_{j},\lambda_{j}-\lambda_{j+1})>0$, where $\lambda_{0}:=\infty$ and $\lambda_{p+1}:=-\infty$. If $v,\hat{v}\in\mathbb{R}^{p}$ satisfy $\Sigma v=\lambda_{j}v$ and $\hat{\Sigma}\hat{v}=\hat{\lambda}_{j}\hat{v}$, then

$$\sin\Theta(\hat{v},v)\leq\frac{2\|\hat{\Sigma}-\Sigma\|_{\mathrm{op}}}{\min(\lambda_{j-1}-\lambda_{j},\lambda_{j}-\lambda_{j+1})}.$$

Moreover, if $\hat{v}^{T}v\geq 0$, then

$$\|\hat{v}-v\|\leq\frac{2^{3/2}\|\hat{\Sigma}-\Sigma\|_{\mathrm{op}}}{\min(\lambda_{j-1}-\lambda_{j},\lambda_{j}-\lambda_{j+1})}.$$
```

## Proof

The source states Corollary 3 as the single-eigenvector special case of Theorem 2, whose proof is in its Appendix. Theorem 2 bounds the Frobenius norm of the sine of the angle between an invariant subspace of the unperturbed matrix and the corresponding subspace of the perturbed matrix by twice the smaller of the operator-norm term and the Frobenius-norm term divided by the gap in the unperturbed eigenvalues; for a single eigenvector this gives the first bound, and the eigenvector-distance bound follows from the identity relating the squared distance of two unit vectors to their angle.

## Remarks

- The source writes the unperturbed and perturbed matrices as `\Sigma` and `\hat{\Sigma}`, the index as `j`, and the angle as `\Theta(\hat{v},v)`. This note writes $A$ and $\tilde{A} = A + E$, uses $k$ as the index, and writes the angle between two unit vectors as $\psi$.
- The gap in the denominator is a gap between eigenvalues of the unperturbed matrix $A$ alone. Unlike the classical Davis–Kahan theorem as stated by [[eldridge2018unperturbed]], the denominator does not involve the perturbed eigenvalues, which is the point of the variant of [[yu2015useful]].
- The statement needs $A$ symmetric. The source also gives an extension to general real matrices for singular vectors in its Theorem 4, which is not stated here.

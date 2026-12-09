---
type: result
summary: For a two-layer ReLU network in the lazy regime, the training residual along each neural tangent kernel eigenfunction decays geometrically at a rate set by its eigenvalue.
rigor: proved
kind: theorem
provenance: published
source: "[[cao2021understanding]]"
locator: "Theorem 4.2"
assumes: ["[[Inputs on the unit sphere]]", "[[Two-layer ReLU network in the lazy regime]]", "[[Gaussian initialization of both layers with a small output scale]]", "[[No explicit regularization]]", "[[Sufficiently many training examples]]"]
independent-of: [target]
shows: ["[[Spectral bias]]"]
review: draft
---

Consider a [[two-layer ReLU network in the lazy regime]] trained on [[inputs on the unit sphere]], from a [[Gaussian initialization of both layers with a small output scale]]. Let $\mu_1\ge\mu_2\ge\cdots$ be the distinct eigenvalues of the integral operator of the [[neural tangent kernel]] with respect to the distribution of the inputs, with orthonormal eigenfunctions $\psi_1,\psi_2,\dots$. For an integer $k$, let $r_k$ be the number of eigenfunctions that belong to the first $k$ distinct eigenvalues, and let $\mu_k$ be the eigenvalue of the last of them. Suppose that these $r_k$ eigenfunctions are bounded on the sphere.

Then for any $\varepsilon>0$, with [[sufficiently many training examples]], a width that is larger than a polynomial in the number of steps, in the inverse of $\mu_k$ and in the inverse of $\varepsilon$, and the learning rate and the output coefficient that the source prescribes, the following holds with probability at least $1-\delta$: the norm of the projection of the training residual after $t$ steps onto the span of those $r_k$ eigenfunctions is at most twice $(1-\mu_k)^t$ times the norm of the projection of the training labels $y$, plus $\varepsilon$. Components along eigendirections with larger eigenvalues therefore decay faster.

> [!notation]
> - $\mu_k$ — the $k$-th distinct eigenvalue of the integral operator of the neural tangent kernel, in decreasing order.
> - $\psi_i$ — the orthonormal eigenfunction of the neural tangent kernel that belongs to $\mu_i$.
> - $r_k$ — the number of eigenfunctions that belong to the first $k$ distinct eigenvalues.
> - $\delta$ — any positive number; $1-\delta$ is the confidence of the bound.
> - $\varepsilon$ — any positive error allowed at the end of training.

```quote
Suppose $|\phi_{j}(\mathbf{x})|\leq M$ for $j\in[r_{k}]$ and $\mathbf{x}\in\mathbb{S}^{d}$. For any $\epsilon,\delta>0$ and integer $k$, if $n\geq\widetilde{\Omega}(\epsilon^{-2}\cdot\max\{(\lambda_{r_{k}}-\lambda_{r_{k}+1})^{-2},M^{4}r_{k}^{2}\})$, $m\geq\widetilde{\Omega}(\mathrm{poly}(T,\lambda_{r_{k}}^{-1},\epsilon^{-1}))$, then with probability at least $1-\delta$, Algorithm 1 with $\eta=\widetilde{\mathcal{O}}(m^{-1}\theta^{-2})$, $\theta=\widetilde{\mathcal{O}}(\epsilon)$ satisfies

$$n^{-1/2}\cdot\|\mathbf{V}_{r_{k}}^{\top}(\mathbf{y}-\widehat{\mathbf{y}}^{(T)})\|_{2}\leq 2(1-\lambda_{r_{k}})^{T}\cdot n^{-1/2}\cdot\|\mathbf{V}_{r_{k}}^{\top}\mathbf{y}\|_{2}+\epsilon.$$
```

## Proof

In the source, Theorem 4.2. The proof writes the gradient descent recursion for the residual, projects it onto the eigenfunctions, and uses a concentration bound on the restrictions of the eigenfunctions to the training inputs (Lemma 4.1).

## Remarks

The bound makes no assumption on the target function: it holds for arbitrary labels, which the source scales to be at most one in absolute value. Nor does it need the inputs to be uniform: the source takes them from any distribution on the unit sphere, and turns to [[inputs uniform on the unit sphere]] for its results on spherical harmonics. The bound on the number of training examples grows with the bound on the eigenfunctions. The loss is the squared loss alone, with [[no explicit regularization]]. The paper states the result in the neural tangent kernel regime and says that a characterization beyond that regime is future work.
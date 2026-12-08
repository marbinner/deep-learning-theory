---
type: result
summary: For a two-layer ReLU network in the lazy regime, the training residual along each neural tangent kernel eigenfunction decays geometrically at a rate set by its eigenvalue.
rigor: proved
kind: theorem
provenance: published
source: "[[cao2021understanding]]"
locator: "Theorem 4.2"
assumes: ["[[Inputs uniform on the unit sphere]]", "[[Two-layer ReLU network in the lazy regime]]"]
review: draft
---

Consider a [[two-layer ReLU network in the lazy regime]] trained on [[inputs uniform on the unit sphere]]. Let $\mu_1\ge\mu_2\ge\cdots$ be the distinct eigenvalues of the integral operator of the [[neural tangent kernel]], with orthonormal eigenfunctions $\psi_1,\psi_2,\dots$. For an integer $k$, let $r_k$ be the number of eigenfunctions that belong to the first $k$ distinct eigenvalues, and let $\mu_k$ be the eigenvalue of the last of them.

Then, under the sample size, width, initialization and step size conditions of the source, for any $\varepsilon>0$ and with probability at least $1-\delta$, the norm of the projection of the training residual after $t$ steps onto the span of those $r_k$ eigenfunctions is at most twice $(1-\mu_k)^t$ times the norm of the projection of the training labels $y$, plus $\varepsilon$. Components along eigendirections with larger eigenvalues therefore decay faster.

> [!notation]
> - $\mu_k$ — the $k$-th distinct eigenvalue of the integral operator of the neural tangent kernel, in decreasing order.
> - $\psi_i$ — the orthonormal eigenfunction of the neural tangent kernel that belongs to $\mu_i$.
> - $r_k$ — the number of eigenfunctions that belong to the first $k$ distinct eigenvalues.
> - $\delta$ — any positive number; $1-\delta$ is the confidence of the bound.
> - $\varepsilon$ — any positive error allowed at the end of training.

## Proof

In the source, Theorem 4.2. The proof writes the gradient descent recursion for the residual, projects it onto the eigenfunctions, and uses a concentration bound on the restrictions of the eigenfunctions to the training inputs (Lemma 4.1).

## Remarks

The bound makes no assumption on the target function: it holds for arbitrary labels. The paper states the result in the neural tangent kernel regime and says that a characterization beyond that regime is future work.
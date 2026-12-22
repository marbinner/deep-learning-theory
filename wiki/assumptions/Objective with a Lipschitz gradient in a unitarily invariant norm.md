---
type: assumption
summary: The objective is a continuously differentiable function of one weight matrix, and its gradient, measured in the dual norm, changes at most in proportion to the change of the matrix in a norm that rotations leave unchanged.
axis: objective
source: "[[shumaylov2026muon]]"
locator: "Section 2.1, Theorem 2.3"
review: draft
---

The objective $\mathcal{L}$ is a continuously differentiable function of one weight matrix $W$. A norm $\lVert \cdot \rVert$ on matrices is **unitarily invariant** if multiplying a matrix by orthogonal matrices from the left and from the right does not change it. For such a norm, with dual norm $\lVert \cdot \rVert_\star$, there is a constant $C$ with

$$\lVert \nabla_W \mathcal{L}(W) - \nabla_W \mathcal{L}(W') \rVert_\star \le C \, \lVert W - W' \rVert \qquad \text{for all } W, W' .$$

> [!notation]
> - $C$ — the Lipschitz constant of the gradient with respect to the chosen norm.

```quote
Let $\|\cdot\|$ be a unitarily invariant matrix norm, and let $\|\cdot\|_{*}$ be its dual norm. Let $f:\mathbb{R}^{m\times n}\to\mathbb{R}$ be continuously differentiable, bounded below by $f_{\min}$, with $L_{\mathcal{X}}$-Lipschitz continuous gradients with respect to $\|\cdot\|$.
```

## Remarks

- A unitarily invariant norm of a matrix depends on its singular values only. The Frobenius norm, the spectral norm and the nuclear norm are examples.
- With the Frobenius norm this is [[Lipschitz gradient of the training objective]] for an objective of one matrix. All norms on a space of matrices are equivalent, so the two conditions differ only in the constant, which can depend on the size of the matrix.

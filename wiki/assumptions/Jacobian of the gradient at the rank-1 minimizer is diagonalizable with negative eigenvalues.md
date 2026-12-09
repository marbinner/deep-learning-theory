---
type: assumption
summary: The Jacobian of the gradient of the loss at the rank-1 minimizer, restricted to the tangent space of the manifold of rank-1 symmetric matrices, is diagonalizable with all eigenvalues negative real numbers.
axis: objective
source: "[[li2021towards]]"
locator: "Assumption K.1"
review: draft
---

Let $f$ be the convex loss of a [[Positive semidefinite symmetric matrix factorization with a convex loss|symmetric positive semidefinite matrix factorization]], and let $W_0$ be a minimizer of $f$ over the positive semidefinite matrices of rank at most $1$. Let $\mathcal{G}(W)$ be the gradient of the loss along the end-to-end dynamics of the deep factorization, and $J(W_0)$ its Jacobian at $W_0$, restricted to the tangent space $\mathcal{T}$ of the manifold of rank-1 symmetric matrices at $W_0$. The **regularity assumption** is that

$$J(W_0)\rvert_{\mathcal{T}} \text{ is diagonalizable and all its eigenvalues are negative real numbers.}$$

> [!notation]
> - $\mathcal{G}(W)$ — the gradient of the loss along the end-to-end dynamics of the deep factorization, as a function of the product matrix $W$.
> - $J(W)$ — the Jacobian of $\mathcal{G}$ at the matrix $W$.
> - $\mathcal{T}$ — the tangent space of the manifold of rank-1 symmetric matrices at $W_0$.
> - $\mu$ — the absolute value of a negative eigenvalue of $J(W_0)$ restricted to $\mathcal{T}$; the source's $\mu_1$ is the largest of them.

```quote
Throughout this section, we assume $\mathrm{rank}({\bm{W}}_{0})=k$ and use $m:=\lambda_{k}({\bm{W}}_{0})$ to denote the $k$-th smallest non-zero eigenvalue of ${\bm{W}}_{0}$. The tangent space of manifold of rank-$k$ symmetric matrices at ${\bm{W}}_{0}$ is ${\mathcal{T}}=\{{\bm{V}}{\bm{W}}_{0}^{\top}+{\bm{W}}_{0}{\bm{V}}^{\top}:{\bm{V}}\in\mathbb{R}^{d\times k}\}$. [...] Let ${\bm{J}}({\bm{W}})$ be the Jacobian of ${\bm{g}}({\bm{W}})$ in (42). [...] Suppose ${\bm{J}}({\bm{W}}_{0})\lvert_{\mathcal{T}}$ diagonalizable and all eigenvalues are negative real numbers.
```

## Remarks

- The assumption is [[li2021towards]]'s Assumption K.1, added to Theorem 6.4 to get linear convergence of the gradient flow trajectory to the rank-1 minimizer: under it, a trajectory that is rank-1 and sufficiently close to $W_0$ converges to $W_0$ at rate $\mathrm{e}^{-\mu_1 t}$ (Theorem K.3 of the source).
- For depth $2$ the assumption is equivalent to strong convexity of the factorized loss at $W_0$, modulo the zero eigenvalues from symmetry; for depth $L \ge 3$ the dynamics is not a gradient flow of a loss, and the source reports that linear convergence is observed in experiments, so the assumption is reasonable.
- The source expects the condition to hold generically and leaves its justification, possibly through a smoothed analysis, to future work.
- The source writes the loss as `f`, the minimizer as `${\bm{W}}_{0}`, the gradient as `${\bm{g}}` and the Jacobian as `${\bm{J}}({\bm{W}}_{0})\lvert_{\mathcal{T}}$`; this wiki writes $f$, $W_0$, $\mathcal{G}$ and $J(W_0)\rvert_{\mathcal{T}}$.

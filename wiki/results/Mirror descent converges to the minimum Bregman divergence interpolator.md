---
type: result
summary: On realizable data and a loss with a unique finite root, mirror descent with respect to any strongly convex potential converges to the interpolator of smallest Bregman divergence to the initialization, whatever the step sizes.
rigor: proved
kind: theorem
provenance: published
source: "[[gunasekar2018characterizing]]"
locator: "Theorem 1"
assumes: ["[[Linear predictor]]", "[[Realizable training data]]", "[[Loss with a unique finite root]]", "[[Mirror descent]]", "[[No explicit regularization]]", "[[Infinite training time]]", "[[Convergence to a global minimum that fits the data]]"]
independent-of: [target]
shows: ["[[Implicit bias]]"]
models: []
review: draft
---

Let the data be [[realizable training data]]: some [[linear predictor]] fits every example exactly, so the set of global minima of the training loss is $\mathcal{G} = \{w : \forall i,\; w^\top x_i = y_i\}$. Let the loss have a [[loss with a unique finite root]], so that the set $\mathcal{G}$ is the same for every loss in the family and the algorithm, not the loss, chooses among its elements. Let training run [[mirror descent]] with respect to a strongly convex potential $\psi$, with no penalty term. If the step sizes are such that the iterates $w_t$ converge to a point $w_\infty$ that fits the data, then that point is the interpolator of smallest Bregman divergence to the initialization:

$$w_\infty = \arg\min_{w \in \mathcal{G}} D_\psi(w, w_0) ,$$

whatever the step-size sequence, provided it converges to a global minimum. In particular, starting at the minimizer of the potential gives the interpolator of smallest potential, $w_\infty = \arg\min_{w \in \mathcal{G}} \psi(w)$.

```quote
For any loss $\ell$ with a unique finite root (Property 1), any realizable dataset $\{x_{n},y_{n}\}_{n=1}^{N}$, and any strongly convex potential $\psi$, consider the mirror descent iterates ${w_{(t)}}$ from eq. (5) for minimizing the empirical loss $\mathcal{L}(w)$ in eq. (1). For all initializations ${w_{(0)}}$, if the step-size sequence $\{\eta_{t}\}_{t}$ is chosen such that the limit point of the iterates $w_{\infty}=\lim_{t\to\infty}{w_{(t)}}$ is a global minimizer of $\mathcal{L}$, i.e., $\mathcal{L}(w_{\infty})=0$, then $w_{\infty}$ is given by [...]
```

> [!notation]
> - $w_\infty$ — the limit of the mirror descent iterates.

## Proof

In the source, Theorem 1. The proof observes that the dual iterates $\nabla \psi(w_t)$ stay in the affine manifold $\nabla \psi(w_0) + \operatorname{span}\{x_1, \dots, x_n\}$ for every step size, so the limit point is determined by the geometry of the potential and not by the path taken; the appendix derives the statement for constrained mirror descent (Theorem 1a) and, for dual momentum started at the minimizer of the potential, for the minimum-potential interpolator (Theorem 1b).

## Remarks

- The result says the selected interpolator depends on the potential $\psi$ and the initialization, not on the step sizes: two mirror descents with the same potential that converge to a global minimum reach the same point whatever their step sizes. Gradient descent is the case $\psi(w) = \tfrac{1}{2}\lVert w \rVert^2$, which gives the minimum Euclidean norm interpolator.
- The statement needs the iterates to converge to a global minimum; the paper does not prove convergence for every step-size sequence, only that the limit, when it fits the data, has the stated form.
- The characterization fails for mirror descent with momentum on the primal variables, where the limit depends on the momentum parameters (Example 3), and for steepest descent with respect to a general norm, where the limit depends on the step size even as it goes to zero (Example 5), both of [[gunasekar2018characterizing]].
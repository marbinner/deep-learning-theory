---
type: result
summary: For matrix factorization regression with commuting measurement matrices, the gradient flow limit as the initialization goes to zero has minimum nuclear norm whenever it exists and fits the measurements.
rigor: proved
kind: theorem
provenance: published
source: "[[gunasekar2017implicit]]"
locator: "Theorem 1"
assumes: ["[[Matrix factorization regression]]", "[[Commuting measurement matrices]]", "[[No explicit regularization]]", "[[Identity initialization at vanishing scale]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]", "[[Convergence to a global minimum that fits the data]]"]
independent-of: [target]
shows: ["[[Implicit bias]]"]
models: ["[[Matrix factorization]]"]
supports: ["[[Factorized gradient flow converges to the minimum nuclear norm solution]]"]
review: draft
---

Consider [[matrix factorization regression]] with [[commuting measurement matrices]] $A_1, \dots, A_k$. Run [[Gradient flow (definition)|gradient flow]] on $\lVert \mathcal{A}(UU^\top) - v \rVert^2$, and let $Z_\infty(\alpha I)$ be the limit of $Z_t = U_t U_t^\top$ when the initial matrix is $\alpha I$, an [[identity initialization at vanishing scale]]. If

$$\hat Z = \lim_{\alpha\to 0} Z_\infty(\alpha I)$$

exists and is a global optimum with $\mathcal{A}(\hat Z) = v$, then

$$\hat Z \in \arg\min_{Z \succeq 0} \left\{ \lVert Z \rVert_\star : \mathcal{A}(Z) = v \right\} .$$

```quote
In the case where matrices $\left\{A_{i}\right\}_{i=1}^{m}$ commute, if $\widehat{X}=\lim_{\alpha\to 0}X_{\infty}(\alpha I)$ exists and is a global optimum for (1) with $\mathcal{A}(\widehat{X})=y$, then $\widehat{X}\in\argmin_{X\succeq 0}\norm{X}_{*}\ \textrm{s.t.}\ \mathcal{A}(X)=y$.
```

> [!notation]
> - $\alpha$ — the scale of the initial matrix.
> - $Z_\infty$ — the limit of $Z_t$ as $t \to \infty$.

## Proof

In the source, Theorem 1. The proof uses that commuting symmetric matrices are simultaneously diagonalizable: the gradient flow keeps the eigenvectors of the initialization, and the Karush–Kuhn–Tucker conditions of the nuclear norm problem follow in the limit.

## Remarks

- The source writes the matrix as `X`, its side length as `n` and the number of measurements as `m`; this page uses $Z$, $D$ and $k$.
- The statement concerns gradient flow with the initialization sent to zero, not finite-step gradient descent from a fixed initialization.
- That the limit exists and fits the measurements is assumed and not proved: it is the condition [[convergence to a global minimum that fits the data]]. The measurements themselves may be any, and the objective is the squared error alone, with [[no explicit regularization]].

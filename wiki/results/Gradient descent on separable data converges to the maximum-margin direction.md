---
type: result
summary: For linearly separable data and a smooth decreasing loss with an exponential tail, gradient descent from any starting point converges in direction to the maximum-margin classifier.
rigor: proved
kind: theorem
provenance: published
source: "[[soudry2018implicit]]"
locator: "Theorem 3"
assumes: ["[[Linearly separable data]]", "[[Linear predictor]]", "[[Smooth decreasing loss with an exponential tail]]", "[[No explicit regularization]]", "[[Gradient descent (definition)]]", "[[Small constant learning rate]]", "[[Infinite training time]]"]
independent-of: [initialization]
uses: ["[[Maximum-margin classifier]]"]
shows: ["[[Implicit bias]]"]
review: draft
---

Let the data be [[linearly separable data]], and let the margin loss $\psi$ satisfy [[smooth decreasing loss with an exponential tail]]. Run [[Gradient descent (definition)|gradient descent]] on the training loss of a [[linear predictor]],

$$\mathcal{L}(w) = \sum_{i=1}^n \psi(y_i w^\top x_i) ,$$

from any initial weight $w_0$, with a fixed learning rate $0 < \eta < 2 / (\beta \sigma_{\max}(X)^2)$, where $\sigma_{\max}(X)$ is the largest singular value of the data matrix $X$. Then there is a vector $\rho_t$ with $\lVert \rho_t \rVert = O(\log\log t)$ such that

$$w_t = \hat w \log t + \rho_t ,$$

where $\hat w$ is the [[maximum-margin classifier]]. Consequently,

$$\lim_{t\to\infty} \frac{w_t}{\lVert w_t \rVert} = \frac{\hat w}{\lVert \hat w \rVert} .$$

For almost every dataset the residual $\rho_t$ is bounded.

> [!notation]
> - $\rho_t$ — the residual of the iterates from $\hat w \log t$.
> - $\sigma_{\max}(X)$ — the largest singular value of the data matrix $X$.

```quote
For any dataset which is linearly separable (Assumption 1), any $\beta$-smooth decreasing loss function (Assumption 1) with an exponential tail (Assumption 3), any stepsize $\eta<2\beta^{-1}\sigma_{\max}^{-2}\left(\text{\(\mathbf{X}\) }\right)$ and any starting point $\mathbf{w}(0)$, the gradient descent iterates (as in eq. 2) will behave as:

$$\mathbf{w}\left(t\right)=\hat{\mathbf{w}}\log t+\boldsymbol{\rho}\left(t\right)\,,$$ (3)

where $\hat{\mathbf{w}}$ is the $L_{2}$ max margin vector (the solution to the hard margin SVM):

$$\hat{\mathbf{w}}=\underset{\mathbf{\mathbf{w}}\in\mathbb{R}^{d}}{\mathrm{argmin}}\left\lVert\mathbf{w}\right\rVert^{2}\,\,\mathrm{s.t.}\,\,\mathbf{w}^{\top}\mathbf{x}_{n}\geq 1,$$ (4)

and the residual grows at most as $\left\lVert{\boldsymbol{\rho}\left(t\right)}\right\rVert=O(\log\log(t))$, and so

$$\lim_{t\rightarrow\infty}\frac{\mathbf{w}\left(t\right)}{\left\|\mathbf{w}\left(t\right)\right\|}=\frac{\hat{\mathbf{w}}}{\left\|\hat{\mathbf{w}}\right\|}.$$
```

## Proof

In the source, Theorem 3. The proof shows that the negative gradient is asymptotically a non-negative combination of the support vectors, which are exactly the Karush–Kuhn–Tucker conditions of the maximum-margin problem. Appendix D of the source derives the rates from the same expansion.

## Remarks

- The source writes the margin loss as `\ell(y w^\top x)` and the iterates as `w(t)`; this page uses $\psi$ and $w_t$.
- The direction converges as $O(\log\log t / \log t)$ in general and as $O(1/\log t)$ for almost every dataset, while the training loss falls as $O(1/t)$.
- The result holds for any starting point and for any small enough step size: a [[small constant learning rate]], with the bound that the statement gives. This is unlike the least-squares result, which needs the zero initialization.
- The training loss is the sum of the losses alone, so there is [[no explicit regularization]], and the limit is that of [[infinite training time]]: at any finite time the direction is not yet the maximum-margin one.

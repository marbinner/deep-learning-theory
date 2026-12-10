---
type: definition
kind: procedure
aliases: [KRR, Kernel ridge estimator]
summary: "Ridge regression in the reproducing kernel Hilbert space of a kernel: the fit that minimizes the squared error over the training sample plus the RKHS norm, written with the Gram matrix of the kernel."
axis: [architecture, objective, algorithm]
source: "[[ghorbani2021linearized]]"
locator: "Section 3.2"
uses: ["[[Ridge estimator]]"]
models: ["[[Kernel ridge regression]]"]
review: draft
---

Let $K$ be a positive semi-definite kernel on the inputs and $K(X, X)$ its $n \times n$ Gram matrix on the training inputs, $K(X, X)_{ij} = K(x_i, x_j)$. **Kernel ridge regression** with penalty $\lambda > 0$ is the estimator that minimizes the sum over the training sample of the squared error plus $\lambda$ times the squared norm in the reproducing kernel Hilbert space $\mathcal{H}$ of $K$:

$$\hat f_\lambda = \arg\min_{f \in \mathcal{H}} \left\{ \sum_{i=1}^{n} \bigl(y_i - f(x_i)\bigr)^2 + \lambda \lVert f \rVert_{\mathcal{H}}^2 \right\},$$

and by the representer theorem its solution is a function of the kernel evaluated at the training inputs,

$$\hat f_\lambda(x) = \sum_{i=1}^{n} \hat a_i \, K(x, x_i), \qquad \hat a = \bigl(K(X, X) + \lambda I_n\bigr)^{-1} y ,$$

that is, the prediction is the labels weighted by the inverse of the Gram matrix plus the penalty.

```quote
Kernel ridge regression is one specific way of selecting the coefficients $\hat{\bm{a}}$ in Eq. (15), namely
by using $\ell(\hat{y},y)=(\hat{y}-y)^{2}$ in Eq. (14). Solving for the coefficients yields
$$\hat{\bm{a}}=({\bm{H}}+\lambda{\mathbf{I}}_{n})^{-1}{\bm{y}},$$
where the kernel matrix ${\bm{H}}=(H_{ij})_{ij\in[n]}$ is given by
$$H_{ij}=h_{d}(\langle{\bm{x}}_{i},{\bm{x}}_{j}\rangle/d),$$
and ${\bm{y}}=(y_{1},\ldots,y_{n})^{\mathsf{T}}$.
The prediction function at location ${\bm{x}}$ is given by
$$\hat{f}_{\lambda}({\bm{x}})={\bm{y}}^{\mathsf{T}}({\bm{H}}+\lambda{\mathbf{I}}_{n})^{-1}{\bm{h}}({\bm{x}}),$$
where
$${\bm{h}}({\bm{x}})=[h_{d}(\langle{\bm{x}},{\bm{x}}_{1}\rangle/d),\ldots,h_{d}(\langle{\bm{x}},{\bm{x}}_{n}\rangle/d)]^{\mathsf{T}}.$$
```

> [!notation]
> - $\hat f_\lambda$ — the fitted function of kernel ridge regression with penalty $\lambda$.
> - $\hat a$ — the coefficients of the fit on the training inputs; $\hat a = (K(X, X) + \lambda I_n)^{-1} y$.

## Remarks

- The source writes the kernel as `H`, its Gram matrix as `H` as well, and the coefficients as `\hat{\bm{a}}`; this note writes the kernel $K$, its Gram matrix $K(X, X)$ and the coefficients $\hat a$, because $H$ is the Hessian in this wiki's notation ([[Notation for training]]). The prediction function it writes as `{\bm{y}}^{\mathsf{T}}({\bm{H}}+\lambda{\mathbf{I}}_{n})^{-1}{\bm{h}}({\bm{x}})`, with `{\bm{h}}({\bm{x}})` the column of kernel values between `{\bm{x}}` and the training inputs.
- The source's objective is the sum over the $n$ examples of the squared error plus $\lambda \lVert f \rVert_{\mathcal{H}}^2$, and this note writes the same objective. When the squared error is averaged over the samples, as the rest of this wiki does, the normal equations carry $n\lambda$ in place of $\lambda$ and the solution is $\hat a = (K(X, X) + n\lambda I_n)^{-1} y$; a source that writes the average keeps its own factor of $n$ in the penalty, as [[mei2022generalization]] does.
- The estimator is [[Ridge estimator|ridge regression]] in the feature space of the kernel: the representer theorem reduces the infinite-dimensional minimization to the $n$ coefficients above, and the solution is linear in the labels, $\hat f_\lambda(X) = K(X, X)\,(K(X, X) + \lambda I_n)^{-1}\, y$.
- The limit $\lambda \to 0$ is an interpolator of the training data: the source states that, under Theorem 4's conditions, taking $\lambda \to 0$ gives a predictor that interpolates $(y_i, x_i)$ (Section 3.4). This note does not claim it is the minimum-norm such fit, which the source does not state here.
- The estimator is the wide limit of the [[Random features model (definition)|random features model]]: as the number of features $m$ of that model grows, ridge regression on its features converges to kernel ridge regression with the kernel that the feature inner products converge to ([[ghorbani2021linearized]], Section 3; [[mei2022generalization]], Section 5.2.2).
- For every $\lambda > 0$ the Gram matrix $K(X, X) + \lambda I_n$ is positive definite, so the $n$ coefficients above are the unique solution of the linear system; this is a consequence of the formula, which the source gives, not a statement it makes.
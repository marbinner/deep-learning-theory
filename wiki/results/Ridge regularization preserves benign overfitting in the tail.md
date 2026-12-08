---
type: result
summary: Under a bounded condition number of the tail Gram matrix, ridge regression has a variance of order k/n plus a tail term and a bias concentrated on the signal left in the tail.
rigor: proved
kind: corollary
provenance: published
source: "[[tsigler2022benign]]"
locator: "Corollary 6"
assumes: ["[[Sub-Gaussian linear regression with correlated covariates]]", "[[Noncritical ridge regularization]]", "[[Bounded condition number of the tail Gram matrix]]"]
uses: ["[[Effective rank of a covariance]]"]
explains: ["[[Benign overfitting]]"]
models: ["[[Linear regression]]"]
review: draft
---

Assume [[Sub-Gaussian linear regression with correlated covariates]] in $\mathbb{R}^p$, with eigenvalues $\nu_i$ of $\Sigma$ as in [[effective rank of a covariance]], and fix a split after $k$ directions. Assume [[Noncritical ridge regularization]] with constant $\tau$ and [[bounded condition number of the tail Gram matrix]] with parameters $\Delta$ and $\kappa$. Let

$$G = \lambda I_n + X X^\top, \qquad \hat\theta = X^\top G^{-1} y ,$$

and let $\mathcal{B} = \lVert\hat\theta(X\theta^\star)-\theta^\star\rVert_\Sigma^2$ and $\mathcal{V} = \operatorname{tr}(G^{-1}X\Sigma X^\top G^{-1})$ be the bias and variance terms. There is a constant $g$, depending only on $\varpi$, $\tau$ and $\kappa$, such that for $k < n/g$ and $\Delta < 1 - g \exp(-n/g)$, with probability at least $1 - \Delta - g \exp(-n/g)$,

$$\frac{\mathcal{B}}{g} \le \lVert\theta^\star_{k:\infty}\rVert_{\Sigma_{k:\infty}}^2 + \lVert\theta^\star_{0:k}\rVert_{\Sigma_{0:k}^{-1}}^2 \left(\frac{\lambda+\sum_{i>k}\nu_i}{n}\right)^2 ,$$

and

$$\frac{\mathcal{V}}{g} \le \frac{k}{n} + \frac{n\sum_{i>k}\nu_i^2}{\left(\lambda+\sum_{i>k}\nu_i\right)^2} .$$

> [!notation]
> - $G$ — the Gram matrix of the training inputs, shifted by the ridge penalty.
> - $g$ — a constant that depends only on the sub-Gaussian parameter of the inputs, the negative-penalty constant and the condition-number bound.

## Proof

In [[tsigler2022benign]], Corollary 6, proved in Appendix I.1 from their Theorem 5.

## Remarks

- The source writes `\lambda_i` for the eigenvalues and $\lambda$ for the penalty; this note writes $\nu_i$ for the eigenvalues and keeps $\lambda$ for the penalty.
- The tail enters the first $k$ directions as an extra ridge penalty $\sum_{i>k}\nu_i$. In the source's Section 7.1 this is read as ridge regression with penalty $\lambda+\sum_{i>k}\nu_i$ on the first $k$ directions, while the tail itself is not estimated.
- Setting $\lambda=0$ gives a bound for minimum-norm interpolation, under the condition-number assumption rather than independence of the input coordinates.
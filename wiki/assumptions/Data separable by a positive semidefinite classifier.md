---
type: assumption
summary: The training data is separable by a positive semidefinite linear classifier, a stronger form of separability than by an arbitrary vector.
axis: data
source: "[[gunasekar2018characterizing]]"
locator: "Theorem 8"
review: draft
---

The training data is **separable by a positive semidefinite classifier**: in the factorized problem, where the predictor is a positive semidefinite matrix $Z = UU^\top$ fitted to the measurements $\langle Z, X_n \rangle$, there is a positive semidefinite matrix $Z \succeq 0$ such that

$$y_n \langle Z, X_n \rangle > 0 \quad \text{for every } n = 1, \dots, n_{\mathrm{train}},$$

where $\langle Z, X_n \rangle = \operatorname{tr}(Z^\top X_n)$. This is [[linearly separable data]] by a classifier restricted to the cone of positive semidefinite matrices.

> [!notation]
> - $Z$ — the positive semidefinite classifier, $Z \succeq 0$; the source writes the predictor as $Z = UU^\top$.
> - $U$ — the factor matrix, with the classifier $Z = UU^\top$.

```quote
For almost all datasets $\{X_{n},y_{n}\}_{n=1}^{N}$ separable by a p.s.d. linear classifier, consider the gradient descent iterates ${U_{(t)}}$ in eq. (18) for minimizing $\bar{\mathcal{L}}(U)$ with the exponential loss $\ell(u,y)=\exp(-uy)$ and the corresponding sequence of linear predictors ${W_{(t)}}$ in eq. (19).
```

## Remarks

- The source states this condition for almost all datasets in Theorem 8, and the margin problem of that theorem is over positive semidefinite classifiers: the limit direction minimizes the nuclear norm $\lVert \cdot \rVert_\star$ over positive semidefinite $Z$ subject to $y_n \langle Z, X_n \rangle \ge 1$ for all $n$.
- It is stronger than [[linearly separable data]], which asks only that some weight vector separate the data; a positive semidefinite classifier is one such classifier in the matrix setting. The source does not define the phrase or relate it to linear separability, so whether it implies that condition is this wiki's reading, not a fact the source states.
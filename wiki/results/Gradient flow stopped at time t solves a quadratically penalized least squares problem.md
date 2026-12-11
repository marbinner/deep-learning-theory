---
type: result
summary: The iterate of gradient flow on least squares at time t is the minimizer of a quadratically penalized least squares problem whose penalty matrix is fixed by t.
rigor: proved
kind: lemma
provenance: published
source: "[[ali2019continuous]]"
locator: "Lemma 4"
assumes: ["[[Linear regression (definition)]]", "[[Gradient flow (definition)]]", "[[Zero initialization]]"]
independent-of: [data, target, regime]
about: ["[[Early stopping]]"]
models: ["[[Linear regression]]"]
review: draft
---

Fix any training inputs $X$ and labels $y$, and run [[Gradient flow (definition)|gradient flow]] on the least squares objective of [[Linear regression (definition)|linear regression]], $\mathcal{L}(\theta) = \frac{1}{2n} \lVert y - X\theta \rVert^2$, from [[zero initialization]]. For every $t > 0$ the iterate $\theta_t$ is a minimizer of the quadratically penalized least squares problem

$$\frac{1}{n} \lVert y - X\theta \rVert^2 + \theta^\top Q_t \theta , \qquad Q_t = \left( \frac{X^\top X}{n} \right) \left( \exp\left( t\,\frac{X^\top X}{n} \right) - I \right)^{+} ,$$

and it is the only minimizer in the row space of $X$. The penalty matrix $Q_t$ acts on an eigenvector of $X^\top X/n$ with eigenvalue $\kappa > 0$ as $\kappa/(\mathrm{e}^{t\kappa} - 1)$, and as zero on the null space. So an early-stopped iterate is exactly the solution of an explicitly penalized problem, and the penalty weakens as $t$ grows.

```quote
Fix $y,X$, and let $X^{T}X/n=VSV^{T}$ be an eigendecomposition.
Under the initial condition $\beta(0)=0$, for all $t>0$, the
solution $\beta(t)$ of the gradient flow problem (3) uniquely solves
the optimization problem

$$\mathop{\mathrm{minimize}}_{\beta\in\mathbb{R}^{p}}\;\frac{1}{n}\|y-X\beta\|_{2}^{2}+\beta^{T}Q_{t}\beta,$$

where $Q_{t}=VS(\exp(tS)-I)^{-1}V^{T}$.
```

> [!notation]
> - $Q_t$ — the penalty matrix of the quadratically penalized problem that the iterate at time $t$ solves.
> - $\kappa$ — an eigenvalue of the sample covariance $X^\top X/n$.
> - $U$ — the orthogonal matrix of the eigenvectors of $X^\top X/n$.
> - $\Lambda$ — the diagonal matrix of the eigenvalues of $X^\top X/n$.

## Proof

The source proves it in the supplement. The stationary condition of the penalized problem is $Q_t \theta = X^\top(y - X\theta)/n$, which is the right-hand side of the gradient flow equation. Writing $X^\top X/n = U \Lambda U^\top$ gives $Q_t = U \Lambda (\exp(t\Lambda) - I)^{-1} U^\top$ on the directions with a positive eigenvalue, and the iterate of [[Gradient flow on least squares has a closed-form solution at every time]] satisfies the stationarity condition there; on the null space both the penalty and the gradient of the data term vanish, so adding a null-space component changes neither.

## Remarks

- The source writes the eigendecomposition as `X^{T}X/n=VSV^{T}` and the penalty as `VS(\exp(tS)-I)^{-1}V^{T}`; this note writes the same matrix as a function of $X^\top X/n$, with the pseudoinverse in place of the inverse on the directions with a zero eigenvalue, and writes $\kappa$ for an eigenvalue.
- The source says the iterate uniquely solves the problem. The penalty vanishes on the null space of $X$, and the data term is left unchanged by adding a vector there, so any vector there can be added to a minimizer; the iterate is the minimizer in the row space of $X$, which is where gradient flow from zero stays.
- Unlike a ridge penalty, which shrinks every direction by the same factor, $Q_t$ penalizes a direction in proportion to $\kappa/(\mathrm{e}^{t\kappa}-1)$, which is larger for the smaller eigenvalues: the directions in which the data carry less signal are penalized more strongly, and the penalty is relaxed as $t$ grows.
- The penalty is a matrix and not a scalar multiple of the identity, so the early-stopped estimate is not a ridge estimator for any one penalty. The next result compares its risk with that of ridge regression at the penalty $1/t$.

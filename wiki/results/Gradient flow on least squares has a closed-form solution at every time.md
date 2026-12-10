---
type: result
summary: Gradient flow on the least squares loss from zero has an exact closed form at every time, in which each eigenvector of the sample covariance is shrunk by one minus an exponential.
rigor: proved
kind: lemma
provenance: published
source: "[[ali2019continuous]]"
locator: "Lemma 1"
assumes: ["[[Linear regression (definition)]]", "[[Gradient flow (definition)]]", "[[Zero initialization]]"]
independent-of: [data, target, regime]
about: ["[[Early stopping]]"]
models: ["[[Linear regression]]"]
review: draft
---

Run [[Gradient flow (definition)|gradient flow]] on the least squares objective of [[Linear regression (definition)|linear regression]], $\mathcal{L}(\theta) = \frac{1}{2n} \lVert y - X\theta \rVert^2$, from [[zero initialization]], $\theta_0 = 0$:

$$\frac{\mathrm{d}\theta_t}{\mathrm{d}t} = \frac{X^\top}{n} \left( y - X\theta_t \right), \qquad t \ge 0 .$$

Then for every training inputs $X$ and labels $y$, and every $t \ge 0$, the iterate is

$$\theta_t = \left(X^\top X\right)^{+} \left( I - \exp\left(-t\,\frac{X^\top X}{n}\right) \right) X^\top y ,$$

where $^{+}$ is the Moore–Penrose pseudoinverse and $\exp$ the matrix exponential. Along an eigenvector of $X^\top X/n$ with eigenvalue $\kappa > 0$ the estimate is the least squares coefficient along that eigenvector multiplied by $1 - \mathrm{e}^{-t\kappa}$, and along the null space it is zero: the shorter the training, the more every direction is shrunk.

```quote
Fix a response $y$ and predictor matrix $X$. Then the gradient flow problem
(3), subject to $\beta(0)=0$, admits the exact solution

$$\hat{\beta}^{\mathrm{gf}}(t)=(X^{T}X)^{+}(I-\exp(-tX^{T}X/n))X^{T}y,$$

(6)

for all $t\geq 0$. Here $A^{+}$ is the Moore-Penrose generalized
inverse of a matrix $A$, and $\exp(A)=I+A+A^{2}/2!+A^{3}/3!+\cdots$ is
the matrix exponential.
```

> [!notation]
> - $\kappa$ — an eigenvalue of the sample covariance $X^\top X/n$.

## Proof

The source verifies the solution by differentiating the right-hand side and using properties of the matrix exponential (Lemma 1). The factor along an eigenvector follows because $X^\top X$ and its exponential commute and act on each eigenspace by a scalar.

## Remarks

- The source writes the parameters as `\beta`, the iterate as `\hat{\beta}^{\mathrm{gf}}(t)` and the transpose as `X^{T}`; this note writes $\theta$, $\theta_t$ and $X^\top$.
- The source's objective is $\frac{1}{2n} \lVert y - X\theta \rVert^2$; half of the wiki's average squared loss. Halving the objective halves the gradient, so the path of this note is the same curve as the path of the average squared loss, read at twice the time.
- The formula shows what the limit of [[infinite training time]] would be: as $t \to \infty$ the factor $1 - \mathrm{e}^{-t\kappa}$ tends to one on every direction with $\kappa > 0$, and the iterate tends to the [[minimum-norm least squares estimator]].
- The source's Eq. (6) is the exact solution of a linear differential equation, not an approximation to gradient descent. The paper bounds the gap between the two by a discretization error that grows with the step size and the time (its Lemma 2).

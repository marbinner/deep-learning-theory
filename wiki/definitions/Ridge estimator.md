---
type: definition
kind: procedure
aliases: [Ridge regression estimator, Ridge regression solution]
summary: The solution of ridge regression written with the Gram matrix of the training inputs, a form that also defines it for a zero or a negative penalty.
axis: algorithm
source: "[[tsigler2022benign]]"
locator: "Section 2.3 and Appendix B"
uses: ["[[Linear regression (definition)]]"]
models: ["[[Linear regression]]"]
review: draft
---

Given training inputs $X \in \mathbb{R}^{n \times p}$ with $p > n$ and rank $n$, labels $y \in \mathbb{R}^n$ and a penalty $\lambda$, the **ridge estimator** is

$$\hat\theta_\lambda = X^\top \left( X X^\top + \lambda I_n \right)^{-1} y ,$$

for every $\lambda$ for which the matrix $X X^\top + \lambda I_n$ is positive definite: every $\lambda$ above minus the smallest eigenvalue of $X X^\top$.

```quote
Therefore, we use the expression $$\hat{\theta}(y):=X^{\top}(\lambda I_{n}+XX^{\top})^{-1}y$$ to define the ridge regression solution for any $\lambda>-\mu_{n}(XX^{\top})$.
```

## Remarks

- For $\lambda > 0$ it is the minimizer of the penalized squared error of [[Linear regression (definition)|linear regression]], $(X^\top X + \lambda I_p)^{-1} X^\top y$, written with the $n \times n$ matrix $X X^\top$ in place of the $p \times p$ matrix $X^\top X$. The source derives one form from the other in its Appendix B.
- For $\lambda = 0$ it is the [[minimum-norm least squares estimator]], which fits the training labels exactly.
- For $\lambda < 0$ the penalized squared error has no minimizer when $p > n$, and the formula is the definition. The estimator is then not an [[exact minimizer of the training objective]].
- The source writes the estimator as `\hat{\theta}(y)` and the smallest eigenvalue of the Gram matrix as `\mu_{n}(XX^{\top})`.

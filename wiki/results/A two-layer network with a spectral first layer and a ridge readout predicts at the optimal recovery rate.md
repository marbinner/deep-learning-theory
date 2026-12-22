---
type: result
summary: "On a target with power-law weights, a wide enough two-layer network whose first layer comes from a spectral estimator and whose readout is fitted by ridge regression has an excess risk that falls at the optimal rate of direction recovery."
rigor: proved
kind: theorem
provenance: published
source: "[[defilippis2026optimal]]"
locator: "Theorem 3.9 and Algorithm 1, Appendix B"
assumes: ["[[Gaussian inputs with the covariance scaled by the input dimension]]", "[[Scale-free sum of even ridge functions with a nonzero second Hermite coefficient]]", "[[Spectral first layer and ridge readout on separate halves of the sample]]", "[[Samples proportional to the dimension, then many samples per dimension and many directions]]", "[[Squared loss]]"]
independent-of: [initialization]
uses: ["[[Spectral estimator of target directions with a gap rule]]", "[[The optimal recovery error of a scale-free target falls as a power of the sample size and then as one over it]]"]
shows: ["[[Neural scaling laws]]"]
quantity: ["[[Excess risk]]"]
models: ["[[Multi-index models]]", "[[Two-layer network]]"]
about: ["[[Neural scaling laws]]", "[[Predicting scaling exponents from data]]"]
review: draft
---

Take the setting of [[A spectral estimator attains the optimal recovery rate of a scale-free target]], with link functions that are also weakly differentiable with $\mathbb{E}\, g_k'(z)^2$ bounded uniformly in $k$. Fit a two-layer network by [[Spectral first layer and ridge readout on separate halves of the sample]]. For every ratio $n/d$ there are a width $m_0$ and a penalty $\lambda_0 > 0$ such that, for every width $m \ge m_0$ and every penalty $0 < \lambda \le \lambda_0$, the expected excess risk satisfies

$$\mathbb{E}\,\bigl(f(x) - f^\star(x)\bigr)^2 \asymp E_{\min},$$

where $E_{\min}$ is the smallest possible recovery error of the directions. For $\gamma > 1/2$ the prediction error thus falls as $(n/d)^{-1 + 1/(2\gamma)}$ until $n/d$ reaches the order of $P^{2\gamma}$, and as $P d / n$ after it.

```quote
For every $\alpha$, there exist a width $p(\alpha)$ and a regularization $\lambda(\alpha)>0$ such that, for $p\geq p(\alpha)$ and $0<\lambda\leq\lambda(\alpha)$, the excess risk $R_{\rm NN}$ eq. (10), where the expectation is over all sources of randomness, of the two-layer neural network eq. (9) trained according to Algorithm 1 satisfies
```

> [!notation]
> - $P$ — the number of directions of the target. Here $P$ counts directions, not parameters.
> - $m_0$ — the width from which the statement holds, a function of $n/d$; the source writes it `p(α)`.
> - $\lambda_0$ — the largest penalty for which it holds, a function of $n/d$.
> - $E_{\min}$ — the smallest possible weighted recovery error of the directions, that of the posterior means.
> - $g_k$ — the function of the $k$-th direction in the target.
> - $z$ — a standard normal variable.

## Proof

In the source, Appendix B. Once the first layer spans the directions that were found, the second stage is random features regression in as many variables as there are directions. That number stays finite as $d \to \infty$, so the readout adds no error of a larger order.

## Remarks

- No gradient descent takes place. The first layer is an eigenvector computation and the second layer a linear solve, and the first layer never sees the errors of the second. This is not a scaling law in training time.
- The theorem does not say how large the width has to be, and gives no exponent in the number of parameters.
- The source does not claim that the rate is that of the smallest possible risk (Remark 3.10).

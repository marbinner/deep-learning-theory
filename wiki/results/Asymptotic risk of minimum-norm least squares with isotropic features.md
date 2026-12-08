---
type: result
summary: In the proportional limit, the risk of minimum-norm least squares on isotropic features is pure variance below the interpolation threshold, diverges at it, and beyond it is a falling variance plus a rising bias.
rigor: proved
kind: theorem
provenance: published
source: "[[hastie2022surprises]]"
locator: "Theorem 1 and Proposition 2"
assumes: ["[[Linear model with additive noise]]", "[[Isotropic features with independent entries]]", "[[Proportional asymptotics]]"]
uses: ["[[Minimum-norm least squares estimator]]", "[[Out-of-sample prediction risk]]"]
explains: ["[[Double descent]]"]
models: ["[[Linear regression]]"]
frameworks: ["[[Random matrix theory]]"]
experiment: least-squares-risk-limit
review: draft
---

Assume the [[linear model with additive noise]] with signal strength $\lVert \beta \rVert^2 = r^2$, [[isotropic features with independent entries]], and [[proportional asymptotics]] with $p/n \to \gamma$. Then the [[out-of-sample prediction risk]] of the [[minimum-norm least squares estimator]] $\hat\beta$ converges almost surely:

$$R_X(\hat\beta; \beta) \to \begin{cases} \sigma^2 \dfrac{\gamma}{1-\gamma} & \text{for } \gamma < 1, \\[2ex] r^2 \left(1 - \dfrac{1}{\gamma}\right) + \sigma^2 \dfrac{1}{\gamma - 1} & \text{for } \gamma > 1. \end{cases}$$

For $\gamma > 1$ the first term is the limit of the squared bias and the second is the limit of the variance. For $\gamma < 1$ there is no bias.

> [!notation]
> - $r$ — the signal strength: the norm $\lVert \beta \rVert$ of the coefficient vector.
> - $\mathrm{SNR}$ — the signal-to-noise ratio, $r^2 / \sigma^2$.

## Proof

In the source. The case $\gamma > 1$ is Theorem 1 of [[hastie2022surprises]], proved in their Appendix C.2; they note that it also follows from their more general Theorem 3 for correlated features. The case $\gamma < 1$ is their Proposition 2, which they describe as a known result of random matrix theory and which needs only a finite fourth moment.

## Remarks

- The risk of the estimator that always predicts zero is $r^2$. The limiting risk tends to this value as $\gamma \to \infty$.
- Write $\mathrm{SNR} = r^2 / \sigma^2$. When $\mathrm{SNR} \le 1$, the limiting risk for $\gamma > 1$ decreases monotonically towards $r^2$ from above. When $\mathrm{SNR} > 1$, it has a local minimum at $\gamma = \sqrt{\mathrm{SNR}} / (\sqrt{\mathrm{SNR}} - 1)$ and approaches $r^2$ from below.

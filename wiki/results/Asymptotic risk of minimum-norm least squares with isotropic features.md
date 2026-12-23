---
type: result
summary: In the proportional limit, the risk of minimum-norm least squares on isotropic features is pure variance below the interpolation threshold, diverges as the aspect ratio approaches one from either side when the noise variance is positive, and beyond it is a falling variance plus a rising bias.
rigor: proved
kind: theorem
provenance: published
source: "[[hastie2022surprises]]"
locator: "Theorem 1 and Proposition 2"
assumes: ["[[Linear model with additive noise]]", "[[Isotropic features with independent entries]]", "[[Linear regression (definition)]]", "[[Minimum-norm least squares estimator]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
quantity: ["[[Out-of-sample prediction risk]]"]
shows: ["[[Double descent]]"]
explains: ["[[Double descent]]"]
models: ["[[Linear regression]]"]
frameworks: ["[[Random matrix theory]]"]
experiment: least-squares-risk-limit
review: source-checked
checked-by: "OpenAI GPT-6.3 Astra"
---

Assume the [[linear model with additive noise]] with signal strength $\lVert \beta \rVert^2 = r^2$ and [[proportional asymptotics]] with $p/n \to \gamma$. Assume further that the inputs are [[isotropic features with independent entries]]. Then the [[out-of-sample prediction risk]] of the [[minimum-norm least squares estimator]] $\hat\beta$ of [[Linear regression (definition)|linear regression]] converges almost surely:

$$R_X(\hat\beta; \beta) \to \begin{cases} \sigma^2 \dfrac{\gamma}{1-\gamma} & \text{for } \gamma < 1, \\[2ex] r^2 \left(1 - \dfrac{1}{\gamma}\right) + \sigma^2 \dfrac{1}{\gamma - 1} & \text{for } \gamma > 1. \end{cases}$$

The two halves have different conditions. The $\gamma < 1$ half is Proposition 2, which needs only a finite fourth moment; it does not require the covariance to be the identity, and holds for any input that is the square root of a deterministic positive-definite covariance matrix times a vector with i.i.d. zero-mean unit-variance entries with a finite fourth moment, provided the smallest eigenvalue of that covariance stays above a positive constant. The $\gamma > 1$ half is Theorem 1, which needs the finite moment of order $4 + \eta$ of [[isotropic features with independent entries]].

For $\gamma > 1$ the first term is the limit of the squared bias and the second is the limit of the variance. For $\gamma < 1$ there is no bias.

> [!notation]
> - $r$ — the signal strength in the well-specified model: the norm $\lVert \beta \rVert$ of the coefficient vector.
> - $\mathrm{SNR}$ — the signal-to-noise ratio in the well-specified model, $r^2 / \sigma^2$.

```quote
Theorem 1. Assume the model (1), (2), where $x\sim P_{x}$ has i.i.d. entries with zero mean, unit variance, and a finite moment of order $4+\eta$, for some $\eta>0$. Also assume that $\|\beta\|_{2}^{2}=r^{2}$ for all $n,p$. Then for the min-norm least squares estimator $\hat{\beta}$ in (4), as $n,p\to\infty$, such that $p/n\to\gamma\in(0,\infty)$, it holds almost surely that

$\displaystyle B_{X}(\hat{\beta};\beta)$ $\displaystyle\to r^{2}\big(1-\frac{1}{\gamma}\big)\,,$ (6)

$\displaystyle V_{X}(\hat{\beta};\beta)$ $\displaystyle\to\sigma^{2}\frac{1}{\gamma-1}\,.$ (7)

[...]

Proposition 2. Assume the model (1), (2), and assume $x\sim P_{x}$ is of the form $x=\Sigma^{1/2}z$, where $z$ is a random vector with i.i.d. entries that have zero mean, unit variance, and a finite 4th moment, and $\Sigma$ is a (sequence of) deterministic positive definite matrix, such that $\lambda_{\min}(\Sigma)\geq c>0$, for all $n,p$ and a constant $c$ (here $\lambda_{\min}(\Sigma)$ is the smallest eigenvalue of $\Sigma$). Then as $n,p\to\infty$, such that $p/n\to\gamma<1$, the risk of the least squares estimator (4) satisfies, almost surely,

$$\lim_{n\to\infty}R_{X}(\hat{\beta};\beta)=\sigma^{2}\frac{\gamma}{1-\gamma}.$$
```

## Proof

In the source. The case $\gamma > 1$ is Theorem 1 of [[hastie2022surprises]], proved in their Appendix C.2; they note that it also follows from their more general Theorem 3 for correlated features. The case $\gamma < 1$ is their Proposition 2, which they describe as a known result of random matrix theory and which needs only a finite fourth moment.

## Remarks

- The risk of the estimator that always predicts zero is $r^2$. The limiting risk tends to this value as $\gamma \to \infty$.
- Write $\mathrm{SNR} = r^2 / \sigma^2$. When $\mathrm{SNR} \le 1$, the limiting risk for $\gamma > 1$ decreases monotonically towards $r^2$ from above. When $\mathrm{SNR} > 1$, it has a local minimum at $\gamma = \sqrt{\mathrm{SNR}} / (\sqrt{\mathrm{SNR}} - 1)$ and approaches $r^2$ from below.
